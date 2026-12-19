import assert from 'node:assert/strict';
import { test } from 'node:test';
import { connectionStatusLabel, statusOfResponse } from '#ui/hooks/use-api/connection-status';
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

test('statusOfResponse decouples per-request 4xx and upstream 502/504 from session health', () => {
  for (const [httpStatus, ok, expected] of [
    [200, true, 'connected'],
    [204, true, 'connected'],
    [304, false, 'connected'],
    [400, false, 'connected'],
    [401, false, 'invalid-token'],
    [403, false, 'connected'],
    [404, false, 'connected'],
    [409, false, 'connected'],
    [422, false, 'connected'],
    [500, false, 'service-error'],
    [501, false, 'connected'],
    [502, false, 'connected'],
    [503, false, 'service-error'],
    [504, false, 'connected'],
    [0, false, 'service-error'],
  ]) {
    assert.equal(
      statusOfResponse(httpStatus, ok),
      expected,
      `HTTP ${httpStatus} (ok=${ok}) should map to ${expected}`,
    );
  }
});

test('204, non-401 4xx, and upstream 502/504 keep the session connected while returning the raw response', async () => {
  const responses = [
    new Response(null, { status: 200 }),
    new Response(null, { status: 204 }),
    Response.json({ code: 'bad_request', message: 'bad payload' }, { status: 400 }),
    Response.json({ code: 'forbidden', message: 'denied' }, { status: 403 }),
    Response.json({ code: 'not_found', message: 'no such key' }, { status: 404 }),
    Response.json({ code: 'conflict', message: 'stale' }, { status: 409 }),
    Response.json({ code: 'upstream', message: 'extension down' }, { status: 502 }),
    Response.json({ code: 'timeout', message: 'upstream timeout' }, { status: 504 }),
  ];
  const session = new ApiSession(
    'valid',
    () => {},
    async () => responses.shift(),
  );
  let notifications = 0;
  const unsubscribe = session.subscribe(() => {
    notifications += 1;
  });

  const first = await session.request('base', '/api/menu');
  assert.equal(first.status, 200);
  assert.deepEqual(session.snapshot().connection, {
    ok: true,
    status: 'connected',
    msg: 'connected',
  });

  const expectedStatuses = [204, 400, 403, 404, 409, 502, 504];
  for (const code of expectedStatuses) {
    const response = await session.request('base', `/api/ext/life-tools/store/key-${code}`);
    assert.equal(response.status, code);
    assert.equal(response.ok, code < 300);
    assert.deepEqual(session.snapshot().connection, {
      ok: true,
      status: 'connected',
      msg: 'connected',
    });
  }
  unsubscribe();
  assert.equal(
    notifications,
    1,
    'staying connected across 204/4xx/502/504 does not emit redundant state updates',
  );
});

test('500 and 503 degrade to service-error, 401 to invalid-token, and network throw to offline; later answers recover', async () => {
  const outcomes = [
    new Response(null, { status: 200 }),
    new Response(null, { status: 500 }),
    new Response(null, { status: 404 }),
    new Response(null, { status: 401 }),
    new Response(null, { status: 204 }),
    new TypeError('Failed to fetch'),
    new Response(null, { status: 200 }),
    new Response(null, { status: 503 }),
  ];
  const session = new ApiSession(
    'valid',
    () => {},
    async () => {
      const next = outcomes.shift();
      if (next instanceof Error) throw next;
      return next;
    },
  );
  const snapshots = [];
  for (let i = 0; i < 8; i += 1) {
    await session.request('base', '/api/menu').catch(() => {});
    snapshots.push({ ...session.snapshot().connection });
  }
  assert.deepEqual(snapshots, [
    { ok: true, status: 'connected', msg: 'connected' },
    { ok: false, status: 'service-error', msg: 'error 500' },
    { ok: true, status: 'connected', msg: 'connected' },
    { ok: false, status: 'invalid-token', msg: 'invalid token' },
    { ok: true, status: 'connected', msg: 'connected' },
    { ok: false, status: 'offline', msg: 'offline' },
    { ok: true, status: 'connected', msg: 'connected' },
    { ok: false, status: 'service-error', msg: 'error 503' },
  ]);
});

test('aborted requests and AbortError rejections never overwrite session connection status', async () => {
  let mode = 'ok';
  const session = new ApiSession(
    'valid',
    () => {},
    async (_url, options) => {
      if (mode === 'ok') return new Response(null, { status: 200 });
      if (mode === 'abort-error')
        throw new DOMException('The operation was aborted.', 'AbortError');
      if (options.signal?.aborted) throw new Error('cancelled by signal');
      return new Response(null, { status: 500 });
    },
  );

  await session.request('base', '/api/menu');
  assert.equal(session.snapshot().connection.status, 'connected');

  mode = 'abort-error';
  await assert.rejects(session.request('base', '/api/ext/slow'), { name: 'AbortError' });
  assert.deepEqual(session.snapshot().connection, {
    ok: true,
    status: 'connected',
    msg: 'connected',
  });

  mode = 'signal';
  const controller = new AbortController();
  controller.abort();
  await assert.rejects(
    session.request('base', '/api/ext/slow', { signal: controller.signal }),
    /cancelled by signal/,
  );
  assert.deepEqual(session.snapshot().connection, {
    ok: true,
    status: 'connected',
    msg: 'connected',
  });
});

test('ignoreConnectionStatus leaves session status untouched and is stripped from fetch init', async () => {
  const receivedInit = [];
  const outcomes = [
    new Response(null, { status: 200 }),
    new Response(null, { status: 500 }),
    new Response(null, { status: 401 }),
    new TypeError('offline'),
  ];
  const session = new ApiSession(
    'valid',
    () => {},
    async (_url, init) => {
      receivedInit.push(init);
      const next = outcomes.shift();
      if (next instanceof Error) throw next;
      return next;
    },
  );

  await session.request('base', '/api/menu');
  assert.equal(session.snapshot().connection.status, 'connected');

  const serverFailure = await session.request('base', '/api/diagnostics/client', {
    method: 'POST',
    ignoreConnectionStatus: true,
  });
  assert.equal(serverFailure.status, 500);
  assert.equal(session.snapshot().connection.status, 'connected');
  assert.equal('ignoreConnectionStatus' in receivedInit.at(-1), false);

  const authFailure = await session.request('base', '/api/metrics/page', {
    method: 'POST',
    ignoreConnectionStatus: true,
  });
  assert.equal(authFailure.status, 401);
  assert.equal(session.snapshot().connection.status, 'connected');

  await assert.rejects(
    session.request('base', '/api/metrics/page', {
      method: 'POST',
      ignoreConnectionStatus: true,
    }),
    TypeError,
  );
  assert.deepEqual(session.snapshot().connection, {
    ok: true,
    status: 'connected',
    msg: 'connected',
  });
});
