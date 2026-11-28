import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

const source = await readFile(new URL('../runtime_api.js', import.meta.url), 'utf8');

function createRuntime({ token = null, savedUrl = 'https://runtime.example/api' } = {}) {
  const values = new Map();
  const localStorage = {
    getItem: key => key === 'janus.runtimeUrl' ? savedUrl : values.get(key) ?? null,
    setItem: (key, value) => values.set(key, String(value)),
  };
  const sessionValues = new Map(token ? [['janus.sessionToken', token]] : []);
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
      json: async () => ({ status: 'ok', data: { accepted: true } }),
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
  });
  return { client: window.janusRuntime, calls };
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

test('private Aria context is disabled by default and no auth header is sent without a session', async () => {
  const { client, calls } = createRuntime();

  await client.ariaChat('conversation-2', 'public-context only');

  assert.equal(calls.length, 1);
  assert.equal(calls[0].options.headers.Authorization, undefined);
  assert.equal(JSON.parse(calls[0].options.body).include_private_context, false);
  assert.equal(JSON.parse(calls[0].options.body).request_id, 'request-uuid-test');
});
