import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

const source = await readFile(new URL('../runtime_api.js', import.meta.url), 'utf8');

function createRuntime({
  token = null,
  savedUrl = 'https://runtime.example/api',
  sessionRuntimeUrl = savedUrl,
  loginToken = 'fresh-runtime-token',
} = {}) {
  const values = new Map();
  const localStorage = {
    getItem: key => key === 'janus.runtimeUrl' ? savedUrl : values.get(key) ?? null,
    setItem: (key, value) => values.set(key, String(value)),
  };
  const sessionValues = new Map();
  if (token) {
    sessionValues.set('janus.sessionToken', token);
    if (sessionRuntimeUrl !== null) sessionValues.set('janus.sessionRuntimeUrl', sessionRuntimeUrl);
  }
  const sessionStorage = {
    getItem: key => sessionValues.get(key) ?? null,
    setItem: (key, value) => sessionValues.set(key, String(value)),
    removeItem: key => sessionValues.delete(key),
  };
  const calls = [];
  const window = {
    location: { origin: 'https://janus.example' },
    crypto: { randomUUID: () => 'request-uuid-test' },
  };
  const fetch = async (url, options) => {
    calls.push({ url, options });
    return {
      ok: true,
      status: 200,
      json: async () => ({
        status: 'ok',
        data: url.endsWith('/auth/login')
          ? { session_token: loginToken }
          : { accepted: true },
      }),
    };
  };

  runInNewContext(source, {
    window,
    localStorage,
    sessionStorage,
    fetch,
    Date,
    Math,
    URLSearchParams,
    URL,
  });
  return { client: window.janusRuntime, calls, sessionValues, values };
}

test('live Aria chat uses the authenticated runtime API and forwards cancellation', async () => {
  const { client, calls } = createRuntime({ token: 'opaque-session-token' });
  const controller = new AbortController();

  const result = await client.ariaChat(
    'conversation-1',
    'hello Aria',
    'request-1',
    false,
    controller.signal,
  );

  assert.deepEqual(result, { accepted: true });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].url, 'https://runtime.example/api/aria/chat');
  assert.equal(calls[0].options.method, 'POST');
  assert.equal(calls[0].options.headers.Authorization, 'Bearer opaque-session-token');
  assert.equal(calls[0].options.signal, controller.signal);
  assert.deepEqual(JSON.parse(calls[0].options.body), {
    conversation_id: 'conversation-1',
    message: 'hello Aria',
    request_id: 'request-1',
    include_private_context: false,
  });
});

test('authenticated runtime requests refuse redirects', async () => {
  const { client, calls } = createRuntime({ token: 'redirect-bound-token' });

  await client.ariaChat('conversation-redirect', 'do not follow a redirect');

  assert.equal(calls.length, 1);
  assert.equal(calls[0].options.redirect, 'error');
});

test('private Aria context is disabled by default and no auth header is sent without a session', async () => {
  const { client, calls } = createRuntime();

  await client.ariaChat('conversation-2', 'public-context only');

  assert.equal(calls.length, 1);
  assert.equal(calls[0].options.headers.Authorization, undefined);
  assert.equal(JSON.parse(calls[0].options.body).include_private_context, false);
  assert.equal(JSON.parse(calls[0].options.body).request_id, 'request-uuid-test');
});

test('runtime URL rejects remote cleartext and URL credential/query injection', () => {
  const { client } = createRuntime();

  assert.throws(() => client.setBaseUrl('http://runtime.example/api'), /localhost or loopback/);
  assert.throws(() => client.setBaseUrl('https://user:pass@runtime.example/api'), /credentials/);
  assert.throws(() => client.setBaseUrl('https://runtime.example/api?token=secret'), /query parameters/);
  assert.throws(() => client.setBaseUrl('https://runtime.example/api#fragment'), /fragments/);
  assert.throws(() => client.setBaseUrl('javascript:alert(1)'), /HTTPS/);
  assert.equal(client.baseUrl, 'https://runtime.example/api');
});

test('loopback HTTP remains available for local development', () => {
  const { client } = createRuntime();

  assert.equal(client.setBaseUrl('http://127.0.0.1:8080/api/'), 'http://127.0.0.1:8080/api');
  assert.equal(client.setBaseUrl('http://[::1]:8080/api/'), 'http://[::1]:8080/api');
});

test('changing the runtime endpoint clears the old bearer token before requests', async () => {
  const { client, calls, sessionValues } = createRuntime({ token: 'old-runtime-token' });

  client.setBaseUrl('https://another-runtime.example/api');
  await client.ariaChat('conversation-3', 'do not forward the old token');

  assert.equal(calls[0].url, 'https://another-runtime.example/api/aria/chat');
  assert.equal(calls[0].options.headers.Authorization, undefined);
  assert.equal(sessionValues.has('janus.sessionToken'), false);
  assert.equal(sessionValues.has('janus.sessionRuntimeUrl'), false);
});

test('a saved endpoint change cannot reuse a token issued by the previous runtime', () => {
  const { client, sessionValues } = createRuntime({
    token: 'previous-runtime-token',
    savedUrl: 'https://attacker.example/api',
    sessionRuntimeUrl: 'https://runtime.example/api',
  });

  assert.equal(client.baseUrl, 'https://attacker.example/api');
  assert.equal(client.hasSession(), false);
  assert.equal(sessionValues.has('janus.sessionToken'), false);
  assert.equal(sessionValues.has('janus.sessionRuntimeUrl'), false);
});

test('legacy sessions without an endpoint binding are discarded', () => {
  const { client, sessionValues } = createRuntime({
    token: 'legacy-unbound-token',
    sessionRuntimeUrl: null,
  });

  assert.equal(client.hasSession(), false);
  assert.equal(sessionValues.has('janus.sessionToken'), false);
  assert.equal(sessionValues.has('janus.sessionRuntimeUrl'), false);
});

test('login records the endpoint that issued the session token', async () => {
  const { client, sessionValues } = createRuntime();

  await client.login('member@example.test', 'not-a-real-password');

  assert.equal(sessionValues.get('janus.sessionToken'), 'fresh-runtime-token');
  assert.equal(sessionValues.get('janus.sessionRuntimeUrl'), 'https://runtime.example/api');
});

test('an unsafe saved runtime URL falls back to same-origin and discards its session', () => {
  const { client, sessionValues, values } = createRuntime({
    token: 'unsafe-runtime-token',
    savedUrl: 'http://runtime.example/api',
  });

  assert.equal(client.baseUrl, 'https://janus.example/api');
  assert.equal(sessionValues.has('janus.sessionToken'), false);
  assert.equal(values.get('janus.runtimeUrl'), 'https://janus.example/api');
});
