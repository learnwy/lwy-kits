import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  DaemonRequestError,
  asDaemonRequestError,
  createDaemonTransport,
  isTransientOfflineError,
  requestJson,
  sendJson,
} from '@learnwy/host';

test('createDaemonTransport in standalone mode throws a typed offline DaemonRequestError', async () => {
  const transport = createDaemonTransport({ standalone: true });
  await assert.rejects(
    () => requestJson(transport, '/api/ping'),
    (error) => {
      assert.ok(error instanceof DaemonRequestError);
      assert.equal(error.daemon.code, 'unavailable');
      assert.equal(error.daemon.check, 'network');
      assert.equal(isTransientOfflineError(error), true);
      return true;
    },
  );
});

test('sendJson serializes JSON payloads and decodes structured daemon refusals', async () => {
  const calls = [];
  const transport = createDaemonTransport({
    fetchImpl: async (input, init) => {
      calls.push({ input, init });
      if (String(input).endsWith('/conflict')) {
        return new Response(
          JSON.stringify({ code: 'conflict', message: 'stale revision', check: 'etag' }),
          { status: 409, headers: { 'content-type': 'application/json' } },
        );
      }
      return new Response(JSON.stringify({ saved: true }), { status: 200 });
    },
  });

  const ok = await sendJson(transport, 'POST', '/api/items', { title: 'hello' });
  assert.deepEqual(ok, { saved: true });
  assert.equal(new Headers(calls[0].init.headers).get('Content-Type'), 'application/json');

  await assert.rejects(
    () => sendJson(transport, 'PUT', '/api/conflict', { rev: 1 }),
    (error) => {
      const typed = asDaemonRequestError(error);
      assert.equal(typed.daemon.status, 409);
      assert.equal(typed.daemon.code, 'conflict');
      assert.equal(typed.daemon.check, 'etag');
      return true;
    },
  );
});
