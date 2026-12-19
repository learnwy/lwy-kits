import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { errorCodeStatus, errorCodeValues } from '@learnwy/host';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// The kit's data layer against a scripted daemon: reads publish only their latest answer,
// `invalidate` refetches the mounted reads it selects, a mutation reports busy/ok/typed error and
// invalidates on success, and the request owner lets only the latest request publish.
const dom = new JSDOM('<!doctype html><body></body>', { url: 'http://localhost/page' });
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node', 'localStorage']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

/** The scripted daemon: each path answers from `routes`; every request is logged. */
const requests = [];
const routes = new Map();
globalThis.fetch = async (url, init = {}) => {
  requests.push(`${init.method ?? 'GET'} ${url}`);
  const answer = routes.get(url);
  if (answer instanceof Error) throw answer;
  return typeof answer === 'function' ? answer(init) : new Response(answer ?? '', { status: 404 });
};

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const resource = await loader.load('/src/hooks/use-resource/index.ts');
const { useApiSession } = await loader.load('/src/hooks/use-api/index.ts');
const { useMutation } = await loader.load('/src/hooks/use-mutation/index.ts');
const { createRequestOwner } = await loader.load('/src/hooks/request-owner/index.ts');
const { useResource, invalidate, sendJson, requestJson, resourceMatches } = resource;

async function mount(element) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(element));
  return {
    container,
    rerender: (next) => act(async () => root.render(next)),
    unmount: () => act(async () => root.unmount()),
  };
}

const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 0)));

test('requestJson types every failure; sendJson sends a JSON body', async () => {
  routes.set('/api/ok', () => Response.json({ n: 1 }));
  routes.set('/api/empty', () => new Response(null, { status: 204 }));
  routes.set('/api/bad', () => new Response('<html>', { status: 200 }));
  routes.set('/api/refused', () =>
    Response.json({ code: 'conflict', message: 'busy', fix: 'wait' }, { status: 409 }),
  );
  routes.set('/api/down', new TypeError('network down'));
  const api = (path, init) => fetch(path, init);
  assert.deepEqual(await requestJson(api, '/api/ok'), { n: 1 });
  assert.equal(await requestJson(api, '/api/empty'), undefined);
  const failure = async (path) => {
    try {
      await requestJson(api, path);
    } catch (error) {
      return [error.name, error.daemon.code, error.daemon.status, error.daemon.check];
    }
  };
  assert.deepEqual(await failure('/api/bad'), [
    'DaemonRequestError',
    'internal',
    200,
    'response-format',
  ]);
  assert.deepEqual(await failure('/api/refused'), [
    'DaemonRequestError',
    'conflict',
    409,
    undefined,
  ]);
  assert.deepEqual(await failure('/api/down'), ['DaemonRequestError', 'unavailable', 0, 'network']);
  let sent;
  routes.set('/api/feature', (init) => {
    sent = [init.method, init.body];
    return Response.json({ id: 'x' });
  });
  assert.deepEqual(await sendJson(api, 'POST', '/api/feature', { a: 1 }), { id: 'x' });
  assert.deepEqual(sent, ['POST', '{"a":1}']);
});

test('matches select exact paths, routes without a query, or a prefix', () => {
  assert.ok(resourceMatches('/api/feature', '/api/feature?r=1'));
  assert.ok(resourceMatches('/api/feature?r=1', '/api/feature?r=1'));
  assert.ok(!resourceMatches('/api/feature?r=2', '/api/feature?r=1'));
  assert.ok(!resourceMatches('/api/feature', '/api/feature/registry'));
  assert.ok(resourceMatches({ prefix: '/api/feature' }, '/api/feature/registry?x=1'));
  assert.ok(!resourceMatches({ prefix: '/api/req' }, '/api/feature'));
});

test('a read publishes, refetches on invalidate keeping its data, and types a failure', async () => {
  let version = 0;
  let gate = Promise.resolve();
  routes.set('/api/registry', async () => {
    await gate;
    return Response.json({ version: ++version });
  });
  routes.set('/api/missing', () =>
    Response.json({ code: 'not_found', message: 'none' }, { status: 404 }),
  );
  const seen = [];
  let sessionConnection;
  function Probe({ path }) {
    const read = useResource(path);
    sessionConnection = useApiSession().connection;
    seen.push(read);
    return null;
  }
  const view = await mount(createElement(Probe, { path: '/api/registry' }));
  await settle();
  assert.deepEqual(seen.at(-1).data, { version: 1 });
  assert.equal(seen.at(-1).loading, false);
  let open;
  gate = new Promise((resolve) => {
    open = resolve;
  });
  await act(async () => {
    assert.equal(invalidate({ prefix: '/api/reg' }), 1);
  });
  // While the refetch runs the last answer stays.
  assert.deepEqual(seen.at(-1).data, { version: 1 });
  assert.equal(seen.at(-1).loading, true);
  open();
  await settle();
  assert.deepEqual(seen.at(-1).data, { version: 2 });
  assert.equal(invalidate('/api/other'), 0);

  await view.rerender(createElement(Probe, { path: '/api/missing' }));
  await settle();
  const missing = seen.at(-1);
  assert.equal(missing.data, null);
  assert.equal(missing.failure.code, 'not_found');
  assert.equal(
    missing.error,
    'Request failed (404): The daemon could not find what was requested.',
  );
  assert.deepEqual(
    sessionConnection,
    { ok: true, status: 'connected', msg: 'connected' },
    'a 404 resource read surfaces locally without degrading the global session',
  );
  await view.unmount();
  assert.equal(invalidate('/api/missing'), 0, 'an unmounted read is no longer registered');
});

test('a mutation is busy, then ok with its result, invalidating the reads it names', async () => {
  let count = 0;
  routes.set('/api/items', () => Response.json({ count }));
  routes.set('/api/items/add', () => {
    count += 1;
    return Response.json({ id: count });
  });
  routes.set('/api/items/fail', () =>
    Response.json({ code: 'bad_request', message: 'no' }, { status: 400 }),
  );
  let read;
  let mutation;
  let failing;
  let sessionConnection;
  function Page() {
    read = useResource('/api/items');
    sessionConnection = useApiSession().connection;
    mutation = useMutation(
      (body, { api, signal }) => sendJson(api, 'POST', '/api/items/add', body, { signal }),
      {
        invalidates: ['/api/items'],
      },
    );
    failing = useMutation((_, { api }) => sendJson(api, 'POST', '/api/items/fail'));
    return null;
  }
  const view = await mount(createElement(Page));
  await settle();
  assert.deepEqual(read.data, { count: 0 });
  let pending;
  await act(async () => {
    pending = mutation.run({ name: 'x' });
  });
  const outcome = await pending;
  await settle();
  assert.deepEqual(outcome, { status: 'ok', result: { id: 1 } });
  assert.equal(mutation.busy, false);
  assert.equal(mutation.ok, true);
  assert.deepEqual(read.data, { count: 1 }, 'the success refetched the list');

  let failed;
  await act(async () => {
    failed = await failing.run(undefined);
  });
  assert.equal(failed.status, 'failed');
  assert.equal(failing.error.daemon.code, 'bad_request');
  assert.equal(failing.message, 'Request failed (400): The daemon refused the request as invalid.');
  assert.equal(failing.ok, false);
  assert.deepEqual(
    sessionConnection,
    { ok: true, status: 'connected', msg: 'connected' },
    'a 400 mutation failure surfaces locally without degrading the global session',
  );
  await view.unmount();
});

test('every ErrorCode has its own sentence in each catalog language', async () => {
  const { requestFailureMessage, errorCodeMessage } = resource;
  for (const locale of ['en', 'zh-CN']) {
    const sentences = errorCodeValues.map((code) => errorCodeMessage(locale, code));
    assert.equal(new Set(sentences).size, errorCodeValues.length, `${locale}: one per code`);
  }
  assert.notEqual(errorCodeMessage('zh-CN', 'internal'), errorCodeMessage('en', 'internal'));
  const refusal = (code) => ({ code, message: 'm', status: errorCodeStatus[code] });
  assert.equal(
    requestFailureMessage('en', refusal('timeout'), false),
    'Request failed (504): The daemon ran out of time handling the request.',
  );
  // A 401 keeps its credential hint, which depends on who holds the token.
  assert.equal(
    requestFailureMessage('en', refusal('unauthorized'), false),
    'Invalid token. Update the daemon token to retry.',
  );
  assert.equal(
    requestFailureMessage('en', { ...refusal('unavailable'), check: 'network', status: 0 }, false),
    'Unable to connect. Check the service and try again.',
  );
});

test('only the latest owned request publishes; cancel resolves cancelled', async () => {
  const owner = createRequestOwner();
  let release;
  const slow = owner.run(
    () =>
      new Promise((resolve) => {
        release = resolve;
      }),
  );
  const fast = owner.run(async () => 'fast');
  release('slow');
  assert.deepEqual(await slow, { status: 'cancelled' });
  assert.deepEqual(await fast, { status: 'loaded', value: 'fast' });
  const failing = await owner.run(async () => {
    throw new Error('boom');
  });
  assert.equal(failing.status, 'failed');
  const held = owner.run(
    (signal) =>
      new Promise((_, reject) =>
        signal.addEventListener('abort', () => reject(new Error('aborted'))),
      ),
  );
  owner.cancel();
  assert.deepEqual(await held, { status: 'cancelled' });
});

test('a failed useResource read automatically refetches when window comes back online', async () => {
  let online = false;
  routes.set('/api/recover', () => {
    if (!online) throw new TypeError('offline');
    return Response.json({ recovered: true });
  });
  let current;
  function RecoverProbe() {
    current = useResource('/api/recover');
    return null;
  }
  const view = await mount(createElement(RecoverProbe));
  await settle();
  assert.equal(current.failure?.check, 'network');
  assert.equal(current.data, null);

  online = true;
  await act(async () => {
    window.dispatchEvent(new dom.window.Event('online'));
  });
  await settle();
  assert.equal(current.failure, null);
  assert.deepEqual(current.data, { recovered: true });
  await view.unmount();
});
