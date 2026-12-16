import assert from 'node:assert/strict';
import { test } from 'node:test';
import { connectionStatusLabel } from '#ui/hooks/use-api/connection-status';
import { connectionStatusMessages } from '#ui/hooks/use-api/connection-status.strings';
import { ApiSession } from '#ui/hooks/use-api/session';

test('each request outcome leaves a typed status that the catalog words', async () => {
  const answers = [
    new Response(null, { status: 401 }),
    Response.json([]),
    null,
    new Response(null, { status: 503 }),
  ];
  const session = new ApiSession(
    'fixture',
    () => {},
    async () => {
      const answer = answers.shift();
      if (answer === null) throw new TypeError('network down');
      return answer;
    },
  );
  const seen = [session.snapshot().connection.status];
  for (let i = 0; i < 4; i += 1) {
    await session.request('base', '/api/menu').catch(() => {});
    seen.push(session.snapshot().connection.status);
  }
  assert.deepEqual(seen, ['connecting', 'invalid-token', 'connected', 'offline', 'service-error']);
  assert.equal(session.snapshot().connection.msg, 'error 503');
  assert.equal(connectionStatusLabel('en', 'invalid-token'), 'Invalid token');
  assert.equal(
    connectionStatusLabel('zh-CN', 'invalid-token'),
    connectionStatusMessages['connectionStatus.invalid-token']['zh-Hans'],
  );
  assert.notEqual(
    connectionStatusMessages['connectionStatus.invalid-token']['zh-Hans'],
    'Invalid token',
  );
});

// Moved from lwy's web/tests/client-behavior.test.mjs with the session adapter; the web app keeps
// the entity-editor cases that combine both.
function deferred() {
  let resolve;
  const promise = new Promise((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

test('changing token notifies subscribers and retries with fresh credentials', async () => {
  const tokens = [];
  const saved = [];
  const session = new ApiSession(
    'expired',
    (token) => saved.push(token),
    async (_url, options) => {
      const token = options.headers.get('Authorization');
      tokens.push(token);
      return Response.json([], { status: token === 'Bearer valid' ? 200 : 401 });
    },
  );
  await session.request('base', '/api/entities/oss');
  assert.equal(session.snapshot().connection.msg, 'invalid token');
  let previous = session.snapshot().token;
  let retry;
  const unsubscribe = session.subscribe(() => {
    const token = session.snapshot().token;
    if (token !== previous) {
      previous = token;
      retry = session.request('base', '/api/entities/oss');
    }
  });
  session.setToken('valid');
  await retry;
  unsubscribe();
  assert.deepEqual(tokens, ['Bearer expired', 'Bearer valid']);
  assert.deepEqual(saved, ['valid']);
  assert.equal(session.snapshot().connection.ok, true);
});

test('old authentication responses cannot overwrite the new session status', async () => {
  const old = deferred();
  const session = new ApiSession(
    'old',
    () => {},
    async (_url, options) =>
      options.headers.get('Authorization') === 'Bearer old' ? old.promise : Response.json([]),
  );
  const pending = session.request('base', '/api/menu');
  session.setToken('new');
  await session.request('base', '/api/menu');
  old.resolve(new Response(null, { status: 401 }));
  await pending;
  assert.equal(session.snapshot().connection.ok, true);
});

test('preserves explicit boundaries, filters, and structured headers', async () => {
  const sent = [];
  const session = new ApiSession(
    'token',
    () => {},
    async (url, options) => {
      sent.push({ url, options });
      return Response.json([]);
    },
  );
  await session.request('self', '/api/events?boundary=work&name=a%26b', {
    headers: new Headers({ 'X-Test': 'yes' }),
  });
  const url = new URL(sent[0].url, 'http://fixture.invalid');
  assert.equal(url.searchParams.get('boundary'), 'work');
  assert.equal(url.searchParams.get('name'), 'a&b');
  assert.equal(sent[0].options.headers.get('X-Test'), 'yes');
});
