import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createHostServer } from '@learnwy/host';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// A static extension page inside the web app's extension frame: a sandboxed iframe whose parent
// serves `lwy.host.v1`. The page's window is a stand-in with just what the host bridge reads (its
// parent, its storage, and message listeners), because jsdom cannot carry messages between an
// opaque-origin frame and its parent.
const listeners = new Set();
const calls = [];
let heldRequest;
let heldEntered;
let heldStopped;
const store = new Map([['lwy-fixture-prefs', { zones: ['UTC'] }]]);
const storeWrites = [];
const parent = {
  postMessage: (message, target) => {
    assert.equal(target, '*', 'a sandboxed page posts with target *');
    server.receive(message);
  },
};
const server = (() => {
  let deliver;
  const host = createHostServer(
    {
      send: (message) => {
        for (const listener of listeners)
          listener({ source: parent, origin: 'null', data: message });
      },
      subscribe(listener) {
        deliver = listener;
        return () => {};
      },
    },
    {
      presentation: () => ({}),
      call: async (path, init, context) => {
        if (path.includes('/api/hosted-held')) {
          context.signal.addEventListener('abort', () => heldStopped(), { once: true });
          heldEntered();
          return await new Promise((resolve) => {
            heldRequest = resolve;
          });
        }
        calls.push({ path, init });
        if (path.includes('/api/ext/life-tools/store/missing'))
          return { status: 404, headers: {}, body: '' };
        if (path.includes('/api/ext/broken/ping')) return { status: 502, headers: {}, body: '' };
        if (path.includes('/api/diagnostics/client')) return { status: 500, headers: {}, body: '' };
        // Both hosts answer an empty body as `''` (the wire's `body` is a required string).
        if (init.method === 'PUT' || init.method === 'DELETE')
          return { status: 204, headers: {}, body: '' };
        return { status: 200, headers: { 'content-type': 'application/json' }, body: '{"ok":1}' };
      },
      storeGet: async (key) => store.get(key),
      storeSet: async (key, value) => {
        storeWrites.push([key, value]);
        store.set(key, value);
      },
    },
  );
  return { host, receive: (message) => deliver(message) };
})();
// The web app's own token sits in the storage the frame would share if it were same-origin. A
// framed page must never ask for it, nor keep its own values there. (In a real sandboxed frame
// every access throws; the kit's presentation defaults still try it once and fall back.)
const storageReads = [];
const spyStorage = {
  getItem(key) {
    storageReads.push(key);
    return key === 'lwy-token' ? 'primary' : null;
  },
  setItem(key) {
    storageReads.push(`set:${key}`);
  },
};
// The document React renders into is jsdom's; the window the kit reads is the stand-in.
const dom = new JSDOM('<!doctype html><body></body>', {
  url: 'http://localhost/ext/page/page.html',
});
const pageWindow = {
  parent,
  localStorage: spyStorage,
  document: dom.window.document,
  // What React DOM reads from its window while committing.
  HTMLIFrameElement: dom.window.HTMLIFrameElement,
  event: undefined,
  addEventListener: (type, listener) => type === 'message' && listeners.add(listener),
  removeEventListener: (type, listener) => type === 'message' && listeners.delete(listener),
};
for (const [name, value] of Object.entries({
  window: pageWindow,
  document: dom.window.document,
  navigator: dom.window.navigator,
  HTMLElement: dom.window.HTMLElement,
  Node: dom.window.Node,
})) {
  Object.defineProperty(globalThis, name, { value, configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createRoot } = await import('react-dom/client');

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { HOST_TOKEN, getToken, useApi, useApiSession } = await loader.load(
  '/src/hooks/use-api/index.ts',
);
const { useResource, sendJson } = await loader.load('/src/hooks/use-resource/index.ts');
const { useMutation } = await loader.load('/src/hooks/use-mutation/index.ts');
const { defineStorageKeys, useLocalStorageValue } = await loader.load(
  '/src/hooks/use-local-storage/index.ts',
);
const { HostStoreProvider } = await loader.load('/src/components/host-store-provider/index.ts');

const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 0)));

/** Mounts `component` as a framed page does: under `HostStoreProvider` (`ExtensionRoot`'s). */
async function render(component) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () =>
    root.render(createElement(HostStoreProvider, null, createElement(component))),
  );
  await settle();
  return root;
}

test('a framed page reads through host.call by default and never reads the token key', async () => {
  assert.equal(getToken(), HOST_TOKEN);
  const seen = [];
  function Probe() {
    seen.push(useResource('/api/worklogs/self'));
    return null;
  }
  const root = await render(Probe);
  assert.deepEqual(seen.at(-1).data, { ok: 1 });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].path, '/api/worklogs/self');
  assert.equal(calls[0].init.method, 'GET');
  assert.equal(
    Object.keys(calls[0].init.headers).some((name) => name.toLowerCase() === 'authorization'),
    false,
    'the host attaches the scoped token; the page sends none',
  );
  assert.equal(storageReads.includes('lwy-token'), false, 'the token key is never read');
  await act(async () => root.unmount());
});

test('a framed 204 write resolves as success, not as no response', async () => {
  let api;
  let mutation;
  function Probe() {
    api = useApi();
    mutation = useMutation((input, { api: request }) =>
      sendJson(request, 'PUT', '/api/fixture/item', input),
    );
    return null;
  }
  const root = await render(Probe);
  let outcome;
  await act(async () => {
    outcome = await mutation.run({ name: 'a' });
  });
  assert.equal(outcome.status, 'ok', `a 204 PUT succeeds (${JSON.stringify(outcome)})`);
  assert.equal(outcome.result, undefined);
  const response = await api('/api/fixture/item', { method: 'DELETE' });
  assert.equal(response.status, 204);
  assert.equal(response.ok, true);
  assert.equal(await response.text(), '');
  assert.deepEqual(
    calls.slice(-2).map((call) => [call.init.method, call.path]),
    [
      ['PUT', '/api/fixture/item'],
      ['DELETE', '/api/fixture/item'],
    ],
  );
  await act(async () => root.unmount());
});

test('a framed page keeps its values in the host store under the same keys', async () => {
  const keys = defineStorageKeys({ prefs: 'lwy-fixture-prefs', order: 'lwy-fixture-order' });
  const seen = [];
  let setOrder;
  function Probe() {
    const [prefs, , loaded] = useLocalStorageValue(keys.prefs, { zones: [] });
    const [order, set] = useLocalStorageValue(keys.order, 'newest');
    setOrder = set;
    seen.push({ prefs, order, loaded });
    return null;
  }
  const root = await render(Probe);
  // The stored document replaces the initial value once the host answers, and `loaded` says
  // so; an absent key keeps its initial value, and nothing is written back until the page sets
  // a value.
  assert.deepEqual(seen[0], { prefs: { zones: [] }, order: 'newest', loaded: false });
  assert.deepEqual(seen.at(-1), { prefs: { zones: ['UTC'] }, order: 'newest', loaded: true });
  assert.deepEqual(storeWrites, []);
  await act(async () => setOrder('oldest'));
  await settle();
  assert.deepEqual(storeWrites, [['lwy-fixture-order', 'oldest']]);
  assert.equal(seen.at(-1).order, 'oldest');
  assert.deepEqual(
    storageReads.filter((key) => key.includes('lwy-fixture') || key.includes('lwy-token')),
    [],
    'neither the page values nor the token go through local storage',
  );
  await act(async () => root.unmount());
});

test('hosted useApi forwards its AbortSignal through the actual shared host', async () => {
  let api;
  function Probe() {
    api = useApi();
    return null;
  }
  const entered = new Promise((resolve) => {
    heldEntered = resolve;
  });
  const stopped = new Promise((resolve) => {
    heldStopped = resolve;
  });
  const root = await render(Probe);
  const controller = new AbortController();
  const request = api('/api/hosted-held', { signal: controller.signal });
  const rejected = assert.rejects(request, { name: 'AbortError' });
  await entered;
  controller.abort();
  await rejected;
  await stopped;
  heldRequest({ status: 200, headers: {}, body: 'obsolete' });
  await act(async () => root.unmount());
});

test('hosted useApi keeps session connected on 404/502 and skips onConn with ignoreConnectionStatus', async () => {
  let api;
  let connection;
  const connEvents = [];
  const onConn = (ok, msg, status) => connEvents.push({ ok, msg, status });
  function Probe() {
    api = useApi('base', onConn);
    connection = useApiSession().connection;
    return null;
  }
  const root = await render(Probe);
  const notFound = await api('/api/ext/life-tools/store/missing');
  assert.equal(notFound.status, 404);
  const upstreamFail = await api('/api/ext/broken/ping');
  assert.equal(upstreamFail.status, 502);
  const ignoredFail = await api('/api/diagnostics/client', {
    method: 'POST',
    ignoreConnectionStatus: true,
  });
  assert.equal(ignoredFail.status, 500);
  await settle();
  assert.deepEqual(connection, { ok: true, status: 'connected', msg: 'connected' });
  assert.deepEqual(connEvents, [
    { ok: true, msg: 'connected', status: 'connected' },
    { ok: true, msg: 'connected', status: 'connected' },
  ]);
  await act(async () => root.unmount());
});
