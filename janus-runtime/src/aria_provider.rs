//! Server-side OpenAI-compatible chat-completions adapter for Aria.
//!
//! Provider credentials remain in protected runtime configuration and are
//! never sent to browser clients or written to the conversation database.

use anyhow::{bail, ensure, Context, Result};
use reqwest::{redirect::Policy, Client, Url};
use serde::{Deserialize, Serialize};
use std::{fs::OpenOptions, future::Future, io::Read, path::Path, pin::Pin, sync::Arc, time::Duration};

const MAX_PROVIDER_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const MAX_PROVIDER_REQUEST_BYTES: usize = 256 * 1024;
const MAX_ASSISTANT_MESSAGE_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct AriaProviderMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct AriaProviderCompletion {
    pub content: String,
    pub provider: String,
    pub model: String,
}

#[derive(Clone)]
pub struct AriaModelProvider {
    endpoint: Url,
    provider_name: String,
    model: String,
    api_key: Option<String>,
    client: Client,
}

#[derive(Serialize)]
struct ChatCompletionRequest<'a> {
    model: &'a str,
    messages: &'a [AriaProviderMessage],
    temperature: f32,
    max_tokens: u16,
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    model: Option<String>,
    choices: Vec<ChatCompletionChoice>,
}

#[derive(Deserialize)]
struct ChatCompletionChoice {
    message: ChatCompletionMessage,
}

#[derive(Deserialize)]
struct ChatCompletionMessage {
    content: Option<String>,
}

/// Provider-neutral asynchronous chat contract used by the authenticated runtime.
/// Implementations own their transport and secret handling; the API layer depends
/// only on this contract, not on a vendor SDK or wire format.
pub trait AriaChatProvider: Send + Sync {
    fn provider_name(&self) -> &str;
    fn model(&self) -> &str;

    fn complete<'a>(
        &'a self,
        messages: &'a [AriaProviderMessage],
    ) -> Pin<Box<dyn Future<Output = Result<AriaProviderCompletion>> + Send + 'a>>;
}

impl AriaChatProvider for AriaModelProvider {
    fn provider_name(&self) -> &str {
        AriaModelProvider::provider_name(self)
    }

    fn model(&self) -> &str {
        AriaModelProvider::model(self)
    }

    fn complete<'a>(
        &'a self,
        messages: &'a [AriaProviderMessage],
    ) -> Pin<Box<dyn Future<Output = Result<AriaProviderCompletion>> + Send + 'a>> {
        Box::pin(AriaModelProvider::complete(self, messages))
    }
}

impl AriaModelProvider {
    /// Load a provider only when both endpoint and model are configured.
    /// A partial configuration is an error rather than a silent fallback.
    pub fn from_environment() -> Result<Option<Self>> {
        let endpoint = std::env::var("JANUS_ARIA_PROVIDER_CHAT_COMPLETIONS_URL").ok();
        let model = std::env::var("JANUS_ARIA_PROVIDER_MODEL").ok();
        match (endpoint, model) {
            (None, None) => Ok(None),
            (Some(endpoint), Some(model)) => {
                let provider_name = std::env::var("JANUS_ARIA_PROVIDER_NAME")
                    .unwrap_or_else(|_| "openai-compatible".to_string());
                let api_key = match std::env::var_os("JANUS_ARIA_PROVIDER_API_KEY_FILE") {
                    Some(path) => Some(read_private_api_key(Path::new(&path))?),
                    None => None,
                };
                Self::new(endpoint, provider_name, model, api_key).map(Some)
            }
            _ => bail!(
                "JANUS_ARIA_PROVIDER_CHAT_COMPLETIONS_URL and JANUS_ARIA_PROVIDER_MODEL must be configured together"
            ),
        }
    }

    fn new(
        endpoint: impl AsRef<str>,
        provider_name: String,
        model: String,
        api_key: Option<String>,
    ) -> Result<Self> {
        ensure!(!provider_name.trim().is_empty() && provider_name.len() <= 64,
            "Aria provider name must contain 1..=64 bytes");
        ensure!(!model.trim().is_empty() && model.len() <= 128,
            "Aria provider model must contain 1..=128 bytes");
        let endpoint = Url::parse(endpoint.as_ref()).context("parsing Aria provider endpoint")?;
        validate_endpoint(&endpoint)?;
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60))
            .redirect(Policy::none())
            .build()
            .context("building Aria provider HTTP client")?;
        Ok(Self { endpoint, provider_name, model, api_key, client })
    }

    pub fn provider_name(&self) -> &str {
        &self.provider_name
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub async fn complete(
        &self,
        messages: &[AriaProviderMessage],
    ) -> Result<AriaProviderCompletion> {
        validate_provider_messages(messages)?;
        let request = ChatCompletionRequest {
            model: &self.model,
            messages,
            temperature: 0.7,
            max_tokens: 2048,
        };
        let body = serde_json::to_vec(&request).context("encoding Aria provider request")?;
        ensure!(body.len() <= MAX_PROVIDER_REQUEST_BYTES, "Aria provider request exceeds the 256 KiB limit");
        let mut builder = self.client
            .post(self.endpoint.clone())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body);
        if let Some(api_key) = &self.api_key {
            builder = builder.bearer_auth(api_key);
        }

        let mut response = builder.send().await.context("sending Aria provider request")?;
        let status = response.status();
        ensure!(status.is_success(), "Aria provider returned HTTP {status}");
        if response.content_length().is_some_and(|length| length > MAX_PROVIDER_RESPONSE_BYTES as u64) {
            bail!("Aria provider response exceeds the 2 MiB limit");
        }

        let mut response_bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.context("reading Aria provider response")? {
            ensure!(
                response_bytes.len().saturating_add(chunk.len()) <= MAX_PROVIDER_RESPONSE_BYTES,
                "Aria provider response exceeds the 2 MiB limit"
            );
            response_bytes.extend_from_slice(&chunk);
        }
        let decoded: ChatCompletionResponse = serde_json::from_slice(&response_bytes)
            .context("decoding OpenAI-compatible Aria provider response")?;
        let content = decoded.choices.into_iter().next()
            .and_then(|choice| choice.message.content)
            .unwrap_or_default();
        let content = content.trim().to_string();
        ensure!(!content.is_empty(), "Aria provider returned an empty assistant message");
        ensure!(content.len() <= MAX_ASSISTANT_MESSAGE_BYTES,
            "Aria assistant response exceeds the 64 KiB storage limit");

        let model = decoded.model
            .filter(|model| !model.trim().is_empty() && model.len() <= 128)
            .unwrap_or_else(|| self.model.clone());
        Ok(AriaProviderCompletion {
            content,
            provider: self.provider_name.clone(),
            model,
        })
    }
}


/// Native Anthropic Messages API adapter. Credentials remain server-side.
#[derive(Clone)]
pub struct AriaAnthropicProvider {
    endpoint: Url,
    model: String,
    api_key: String,
    client: Client,
}

#[derive(Serialize)]
struct AnthropicRequest<'a> {
    model: &'a str,
    max_tokens: u16,
    messages: Vec<AnthropicInputMessage<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
}

#[derive(Serialize)]
struct AnthropicInputMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct AnthropicResponse {
    model: Option<String>,
    content: Vec<AnthropicContentBlock>,
}

#[derive(Deserialize)]
struct AnthropicContentBlock {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
}

impl AriaAnthropicProvider {
    pub fn from_environment() -> Result<Option<Self>> {
        let model = std::env::var("JANUS_ARIA_ANTHROPIC_MODEL").ok();
        let key_path = std::env::var_os("JANUS_ARIA_ANTHROPIC_API_KEY_FILE");
        match (model, key_path) {
            (None, None) => Ok(None),
            (Some(model), Some(path)) => {
                let endpoint = std::env::var("JANUS_ARIA_ANTHROPIC_MESSAGES_URL")
                    .unwrap_or_else(|_| "https://api.anthropic.com/v1/messages".to_string());
                let api_key = read_private_api_key(Path::new(&path))?;
                Self::new(endpoint, model, api_key).map(Some)
            }
            _ => bail!("JANUS_ARIA_ANTHROPIC_MODEL and JANUS_ARIA_ANTHROPIC_API_KEY_FILE must be configured together"),
        }
    }

    fn new(endpoint: impl AsRef<str>, model: String, api_key: String) -> Result<Self> {
        ensure!(!model.trim().is_empty() && model.len() <= 128,
            "Anthropic model must contain 1..=128 bytes");
        ensure!(!api_key.trim().is_empty() && api_key.len() <= 4096,
            "Anthropic API key must contain 1..=4096 bytes");
        let endpoint = Url::parse(endpoint.as_ref()).context("parsing Anthropic endpoint")?;
        validate_endpoint(&endpoint)?;
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60))
            .redirect(Policy::none())
            .build()
            .context("building Anthropic HTTP client")?;
        Ok(Self { endpoint, model, api_key, client })
    }

    async fn complete(&self, messages: &[AriaProviderMessage]) -> Result<AriaProviderCompletion> {
        validate_provider_messages(messages)?;
        let mut system_parts = Vec::new();
        let mut input = Vec::new();
        for message in messages {
            match message.role.as_str() {
                "system" => system_parts.push(message.content.as_str()),
                "user" | "assistant" => input.push(AnthropicInputMessage {
                    role: &message.role,
                    content: &message.content,
                }),
                _ => bail!("Anthropic chat supports only system, user, and assistant roles"),
            }
        }
        ensure!(!input.is_empty(), "Anthropic request must contain a user or assistant message");
        let request = AnthropicRequest {
            model: &self.model,
            max_tokens: 2048,
            messages: input,
            system: if system_parts.is_empty() { None } else {
                Some(system_parts.join("\n\n"))
            },
        };
        let body = serde_json::to_vec(&request).context("encoding Anthropic request")?;
        ensure!(body.len() <= MAX_PROVIDER_REQUEST_BYTES, "Anthropic request exceeds the 256 KiB limit");
        let mut response = self.client.post(self.endpoint.clone())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .body(body)
            .send().await.context("sending Anthropic request")?;
        let status = response.status();
        ensure!(status.is_success(), "Anthropic provider returned HTTP {status}");
        if response.content_length().is_some_and(|length| length > MAX_PROVIDER_RESPONSE_BYTES as u64) {
            bail!("Anthropic response exceeds the 2 MiB limit");
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.context("reading Anthropic response")? {
            ensure!(bytes.len().saturating_add(chunk.len()) <= MAX_PROVIDER_RESPONSE_BYTES,
                "Anthropic response exceeds the 2 MiB limit");
            bytes.extend_from_slice(&chunk);
        }
        let decoded: AnthropicResponse = serde_json::from_slice(&bytes)
            .context("decoding Anthropic response")?;
        let content = decoded.content.into_iter()
            .filter(|block| block.kind == "text")
            .filter_map(|block| block.text)
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();
        ensure!(!content.is_empty(), "Anthropic returned no text content");
        ensure!(content.len() <= MAX_ASSISTANT_MESSAGE_BYTES,
            "Aria assistant response exceeds the 64 KiB storage limit");
        let model = decoded.model
            .filter(|value| !value.trim().is_empty() && value.len() <= 128)
            .unwrap_or_else(|| self.model.clone());
        Ok(AriaProviderCompletion {
            content,
            provider: "anthropic".into(),
            model,
        })
    }
}

impl AriaChatProvider for AriaAnthropicProvider {
    fn provider_name(&self) -> &str { "anthropic" }
    fn model(&self) -> &str { &self.model }
    fn complete<'a>(&'a self, messages: &'a [AriaProviderMessage])
        -> Pin<Box<dyn Future<Output = Result<AriaProviderCompletion>> + Send + 'a>> {
        Box::pin(AriaAnthropicProvider::complete(self, messages))
    }
}

/// Select a concrete protocol without changing the runtime chat contract.
pub fn provider_from_environment() -> Result<Option<Arc<dyn AriaChatProvider>>> {
    match std::env::var("JANUS_ARIA_PROVIDER_KIND")
        .unwrap_or_else(|_| "openai-compatible".into()).as_str() {
        "openai-compatible" => Ok(AriaModelProvider::from_environment()?
            .map(|provider| Arc::new(provider) as Arc<dyn AriaChatProvider>)),
        "anthropic" => Ok(AriaAnthropicProvider::from_environment()?
            .map(|provider| Arc::new(provider) as Arc<dyn AriaChatProvider>)),
        other => bail!("unsupported JANUS_ARIA_PROVIDER_KIND value: {other}"),
    }
}


fn validate_provider_messages(messages: &[AriaProviderMessage]) -> Result<()> {
    ensure!(
        !messages.is_empty() && messages.len() <= 32,
        "Aria provider request must contain 1..=32 messages"
    );
    let content_bytes = messages.iter().try_fold(0usize, |total, message| {
        total.checked_add(message.content.len())
            .ok_or_else(|| anyhow::anyhow!("Aria provider request size overflow"))
    })?;
    ensure!(
        content_bytes <= MAX_PROVIDER_REQUEST_BYTES,
        "Aria provider request exceeds the 256 KiB limit"
    );
    Ok(())
}

fn validate_endpoint(endpoint: &Url) -> Result<()> {
    ensure!(endpoint.username().is_empty() && endpoint.password().is_none(),
        "Aria provider endpoint must not embed credentials");
    ensure!(endpoint.query().is_none() && endpoint.fragment().is_none(),
        "Aria provider endpoint must not contain a query or fragment");
    match endpoint.scheme() {
        "https" => Ok(()),
        "http" => {
            let host = endpoint.host_str().unwrap_or_default();
            ensure!(
                matches!(host, "localhost" | "127.0.0.1" | "::1"),
                "unencrypted HTTP is allowed only for a loopback Aria provider"
            );
            Ok(())
        }
        _ => bail!("Aria provider endpoint must use HTTPS or loopback HTTP"),
    }
}

#[cfg(unix)]
fn validate_provider_key_owner(file_uid: u32, runtime_uid: u32) -> Result<()> {
    ensure!(
        file_uid == runtime_uid,
        "Aria provider key file must be owned by the runtime user"
    );
    Ok(())
}

fn read_private_api_key(path: &Path) -> Result<String> {
    let mut options = OpenOptions::new();
    options.read(true);

    // On Unix, open the path itself without following a symlink. Checking
    // metadata before opening is insufficient: an attacker could swap the path
    // between the check and read. O_NONBLOCK also prevents FIFO startup hangs.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC);
    }
    #[cfg(not(unix))]
    {
        let path_metadata = std::fs::symlink_metadata(path)
            .with_context(|| format!("reading Aria provider key metadata at {}", path.display()))?;
        ensure!(path_metadata.file_type().is_file(),
            "Aria provider key path must be a regular, non-symlink file");
    }

    let file = options
        .open(path)
        .with_context(|| format!("opening Aria provider key file at {}", path.display()))?;
    // Validate the opened descriptor, not a separate path lookup.
    let metadata = file
        .metadata()
        .with_context(|| format!("reading opened Aria provider key metadata at {}", path.display()))?;
    ensure!(metadata.file_type().is_file(),
        "Aria provider key path must be a regular, non-symlink file");
    ensure!(metadata.len() > 0 && metadata.len() <= 4096,
        "Aria provider key file must contain 1..=4096 bytes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        validate_provider_key_owner(metadata.uid(), unsafe { libc::geteuid() })?;
        ensure!(metadata.permissions().mode() & 0o077 == 0,
            "Aria provider key file permissions must be owner-only (0600)");
    }

    // Bound the actual read too, so a file that grows after fstat cannot exceed
    // the configured secret-size limit.
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(4097)
        .read_to_end(&mut bytes)
        .with_context(|| format!("reading Aria provider key file at {}", path.display()))?;
    ensure!(!bytes.is_empty() && bytes.len() <= 4096,
        "Aria provider key file must contain 1..=4096 bytes");
    let key = String::from_utf8(bytes).context("Aria provider key file is not valid UTF-8")?;
    let key = key.trim();
    ensure!(!key.is_empty() && !key.chars().any(char::is_whitespace),
        "Aria provider key file must contain one non-empty token");
    Ok(key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::post, Json, Router};
    use serde_json::{json, Value};

    #[test]
    fn rejects_remote_plain_http_and_embedded_credentials() {
        assert!(AriaModelProvider::new(
            "http://example.com/v1/chat/completions", "test".into(), "model".into(), None
        ).is_err());
        assert!(AriaModelProvider::new(
            "https://user:secret@example.com/v1/chat/completions", "test".into(), "model".into(), None
        ).is_err());
    }

    #[test]
    fn allows_https_and_loopback_http_endpoints() {
        assert!(AriaModelProvider::new(
            "https://api.example.com/v1/chat/completions", "test".into(), "model".into(), None
        ).is_ok());
        assert!(AriaModelProvider::new(
            "http://127.0.0.1:11434/v1/chat/completions", "local".into(), "model".into(), None
        ).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn provider_api_key_file_must_be_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::temp_dir().join(format!(
            "janus-aria-provider-key-{}-{}.txt",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::write(&path, "test-secret-token\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(read_private_api_key(&path).is_err());
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(read_private_api_key(&path).unwrap(), "test-secret-token");
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn provider_client_does_not_follow_redirects() {
        async fn redirect() -> axum::http::StatusCode {
            axum::http::StatusCode::TEMPORARY_REDIRECT
        }
        async fn target() -> Json<Value> {
            Json(json!({
                "model": "redirected",
                "choices": [{"message": {"content": "should not be reached"}}]
            }))
        }
        let app = Router::new()
            .route("/v1/chat/completions", post(redirect))
            .route("/target", post(target));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });
        let provider = AriaModelProvider::new(
            format!("http://{address}/v1/chat/completions"),
            "local-test".into(),
            "test-model".into(),
            None,
        ).unwrap();
        assert!(provider.complete(&[
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.is_err());
    }

    #[tokio::test]
    async fn sends_openai_compatible_messages_and_parses_assistant_reply() {
        async fn complete(Json(payload): Json<Value>) -> Json<Value> {
            assert_eq!(payload["model"], "test-model");
            assert_eq!(payload["messages"][0]["role"], "system");
            assert_eq!(payload["messages"][1]["content"], "Hello");
            Json(json!({
                "model": "test-model-returned",
                "choices": [{"message": {"content": "Hello from Aria"}}]
            }))
        }

        let app = Router::new().route("/v1/chat/completions", post(complete));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let provider: Box<dyn AriaChatProvider> = Box::new(AriaModelProvider::new(
            format!("http://{address}/v1/chat/completions"),
            "local-test".into(),
            "test-model".into(),
            None,
        ).unwrap());
        let completion = provider.complete(&[
            AriaProviderMessage { role: "system".into(), content: "You are Aria.".into() },
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.unwrap();

        assert_eq!(completion.content, "Hello from Aria");
        assert_eq!(completion.provider, "local-test");
        assert_eq!(completion.model, "test-model-returned");
    }
    #[tokio::test]
    async fn rejects_provider_http_errors_without_exposing_response_bodies() {
        async fn unavailable() -> axum::http::StatusCode {
            axum::http::StatusCode::SERVICE_UNAVAILABLE
        }
        let app = Router::new().route("/v1/chat/completions", post(unavailable));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });
        let provider = AriaModelProvider::new(
            format!("http://{address}/v1/chat/completions"),
            "local-test".into(), "test-model".into(), None,
        ).unwrap();
        let error = provider.complete(&[
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.unwrap_err();
        assert!(error.to_string().contains("HTTP 503"));
    }

    #[tokio::test]
    async fn rejects_empty_and_oversized_provider_completions() {
        async fn empty() -> Json<Value> {
            Json(json!({"model":"test-model","choices":[{"message":{"content":"  "}}]}))
        }
        let app = Router::new().route("/v1/chat/completions", post(empty));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });
        let provider = AriaModelProvider::new(
            format!("http://{address}/v1/chat/completions"),
            "local-test".into(), "test-model".into(), None,
        ).unwrap();
        let error = provider.complete(&[
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.unwrap_err();
        assert!(error.to_string().contains("empty assistant message"));

        async fn oversized() -> axum::response::Response {
            axum::response::Response::builder()
                .status(axum::http::StatusCode::OK)
                .header(axum::http::header::CONTENT_TYPE, "application/json")
                .body(axum::body::Body::from(vec![
                    b'x';
                    MAX_PROVIDER_RESPONSE_BYTES + 1
                ]))
                .unwrap()
        }
        let app = Router::new().route("/v1/chat/completions", post(oversized));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });
        let provider = AriaModelProvider::new(
            format!("http://{address}/v1/chat/completions"),
            "local-test".into(), "test-model".into(), None,
        ).unwrap();
        let error = provider.complete(&[
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.unwrap_err();
        assert!(error.to_string().contains("2 MiB limit"));
    }

    #[tokio::test]
    async fn anthropic_adapter_rejects_non_success_provider_status() {
        async fn unavailable() -> axum::http::StatusCode {
            axum::http::StatusCode::TOO_MANY_REQUESTS
        }
        let app = Router::new().route("/v1/messages", post(unavailable));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });
        let provider = AriaAnthropicProvider::new(
            format!("http://{address}/v1/messages"),
            "claude-test".into(), "test-key".into(),
        ).unwrap();
        let error = provider.complete(&[
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.unwrap_err();
        assert!(error.to_string().contains("HTTP 429"));
    }

    #[tokio::test]
    async fn anthropic_adapter_sends_native_messages_and_parses_text_blocks() {
        async fn complete(
            headers: axum::http::HeaderMap,
            Json(payload): Json<Value>,
        ) -> Json<Value> {
            assert_eq!(headers.get("x-api-key").unwrap(), "test-anthropic-key");
            assert_eq!(headers.get("anthropic-version").unwrap(), "2023-06-01");
            assert_eq!(payload["model"], "claude-test");
            assert_eq!(payload["system"], "You are Aria.");
            assert_eq!(payload["messages"][0]["role"], "user");
            assert_eq!(payload["messages"][0]["content"], "Hello");
            Json(json!({
                "model": "claude-test-returned",
                "content": [
                    {"type": "text", "text": "Hello "},
                    {"type": "tool_use", "id": "ignored"},
                    {"type": "text", "text": "from Aria"}
                ]
            }))
        }

        let app = Router::new().route("/v1/messages", post(complete));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });
        let provider: Box<dyn AriaChatProvider> = Box::new(AriaAnthropicProvider::new(
            format!("http://{address}/v1/messages"),
            "claude-test".into(),
            "test-anthropic-key".into(),
        ).unwrap());
        let completion = provider.complete(&[
            AriaProviderMessage { role: "system".into(), content: "You are Aria.".into() },
            AriaProviderMessage { role: "user".into(), content: "Hello".into() },
        ]).await.unwrap();

        assert_eq!(completion.content, "Hello \nfrom Aria");
        assert_eq!(completion.provider, "anthropic");
        assert_eq!(completion.model, "claude-test-returned");
    }

    #[tokio::test]
    async fn anthropic_adapter_does_not_follow_redirects() {
        async fn redirect() -> axum::response::Response {
            axum::response::Response::builder()
                .status(axum::http::StatusCode::TEMPORARY_REDIRECT)
                .header(axum::http::header::LOCATION, "/target")
                .body(axum::body::Body::empty())
                .unwrap()
        }
        async fn target() -> Json<Value> {
            Json(json!({
                "model": "redirected",
                "content": [{ "type": "text", "text": "redirect target must not be reached" }]
            }))
        }

        let app = Router::new()
            .route("/v1/messages", post(redirect))
            .route("/target", post(target));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });

        let provider = AriaAnthropicProvider::new(
            format!("http://{address}/v1/messages"),
            "claude-test".into(),
            "test-key".into(),
        )
        .unwrap();
        let error = provider
            .complete(&[AriaProviderMessage {
                role: "user".into(),
                content: "Hello".into(),
            }])
            .await
            .unwrap_err();
        assert!(error.to_string().contains("HTTP 307"));
    }

    #[tokio::test]
    async fn anthropic_adapter_rejects_tool_and_developer_transcript_roles() {
        let provider = AriaAnthropicProvider::new(
            "http://127.0.0.1:9/v1/messages",
            "claude-test".into(),
            "test-key".into(),
        )
        .unwrap();

        for role in ["tool", "developer", "function"] {
            let error = provider
                .complete(&[AriaProviderMessage {
                    role: role.into(),
                    content: "Untrusted external transcript content".into(),
                }])
                .await
                .unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("only system, user, and assistant"),
                "unexpected error for role {role}: {error}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn provider_api_key_file_requires_runtime_user_ownership() {
        assert!(validate_provider_key_owner(1000, 1000).is_ok());
        assert!(validate_provider_key_owner(1001, 1000).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn provider_api_key_file_rejects_fifo_without_blocking() {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;

        let path = std::env::temp_dir().join(format!(
            "janus-aria-provider-key-fifo-{}-{}.pipe",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let encoded = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(encoded.as_ptr(), 0o600) },
            0,
            "create FIFO fixture"
        );
        let result = read_private_api_key(&path);
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err(), "a FIFO must never be accepted as a key file");
    }

    #[cfg(unix)]
    #[test]
    fn provider_api_key_file_rejects_symlinks() {
        use std::os::unix::fs::{symlink, PermissionsExt};

        let suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let target = std::env::temp_dir().join(format!(
            "janus-aria-provider-key-target-{}-{suffix}.txt",
            std::process::id()
        ));
        let link = std::env::temp_dir().join(format!(
            "janus-aria-provider-key-link-{}-{suffix}.txt",
            std::process::id()
        ));

        std::fs::write(&target, "private-test-token\n").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&target, &link).unwrap();

        assert!(
            read_private_api_key(&link).is_err(),
            "a symlink must not be accepted even when its target is owner-only"
        );

        std::fs::remove_file(&link).unwrap();
        std::fs::remove_file(&target).unwrap();
    }

    #[tokio::test]
    async fn rejects_oversized_openai_compatible_request_before_network_io() {
        let provider = AriaModelProvider::new(
            "http://127.0.0.1:1/v1/chat/completions",
            "local-test".into(),
            "test-model".into(),
            None,
        ).unwrap();
        let error = provider.complete(&[
            AriaProviderMessage {
                role: "user".into(),
                content: "x".repeat(MAX_PROVIDER_REQUEST_BYTES + 1),
            },
        ]).await.unwrap_err();
        assert!(error.to_string().contains("256 KiB limit"));
    }

    #[tokio::test]
    async fn rejects_oversized_anthropic_request_before_network_io() {
        let provider = AriaAnthropicProvider::new(
            "http://127.0.0.1:1/v1/messages",
            "test-model".into(),
            "test-key".into(),
        ).unwrap();
        let error = provider.complete(&[
            AriaProviderMessage {
                role: "user".into(),
                content: "x".repeat(MAX_PROVIDER_REQUEST_BYTES + 1),
            },
        ]).await.unwrap_err();
        assert!(error.to_string().contains("256 KiB limit"));
    }

    #[tokio::test]
    async fn rejects_json_escaping_expansion_over_provider_request_limit() {
        let content = "\"".repeat(MAX_PROVIDER_REQUEST_BYTES / 2 + 1);
        assert!(content.len() <= MAX_PROVIDER_REQUEST_BYTES);

        let provider = AriaModelProvider::new(
            "http://127.0.0.1:1/v1/chat/completions",
            "local-test".into(),
            "test-model".into(),
            None,
        )
        .unwrap();
        let error = provider
            .complete(&[AriaProviderMessage {
                role: "user".into(),
                content: content.clone(),
            }])
            .await
            .unwrap_err();
        assert!(error.to_string().contains("256 KiB limit"));
    }

    #[tokio::test]
    async fn anthropic_rejects_json_escaping_expansion_over_provider_request_limit() {
        let content = "\"".repeat(MAX_PROVIDER_REQUEST_BYTES / 2 + 1);
        assert!(content.len() <= MAX_PROVIDER_REQUEST_BYTES);

        let provider = AriaAnthropicProvider::new(
            "http://127.0.0.1:1/v1/messages",
            "test-model".into(),
            "test-key".into(),
        )
        .unwrap();
        let error = provider
            .complete(&[AriaProviderMessage {
                role: "user".into(),
                content,
            }])
            .await
            .unwrap_err();
        assert!(error.to_string().contains("256 KiB limit"));
    }
}
