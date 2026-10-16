import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createHostServer } from '@lwy/host';
import { createSsrLoader } from '@lwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createServer } from 'vite';

// A static extension page opted into the host's session inside the console's extension frame:
// a same-origin iframe whose parent serves `lwy.host.v1`. The page's window is a stand-in with
// just what the host bridge reads (its parent, origin, and message listeners), because jsdom gives
// an iframe an opaque origin that cannot carry same-origin messages.
const origin = 'http://localhost';
const listeners = new Set();
const calls = [];
const parent = {
  postMessage: (message, target) => {
    assert.equal(target, origin);
    server.receive(message);
  },
};
const server = (() => {
  let deliver;
  const host = createHostServer(
    {
      send: (message) => {
        for (const listener of listeners) listener({ source: parent, origin, data: message });
      },
      subscribe(listener) {
        deliver = listener;
        return () => {};
      },
    },
    {
      presentation: () => ({}),
      call: async (path, init) => {
        calls.push({ path, init });
        return { status: 200, headers: { 'content-type': 'application/json' }, body: '{"ok":1}' };
      },
    },
  );
  return { host, receive: (message) => deliver(message) };
})();
// The document React renders into is jsdom's; the window the kit reads is the stand-in.
const dom = new JSDOM('<!doctype html><body></body>', { url: `${origin}/ext/page/page.html` });
const pageWindow = {
  parent,
  location: { origin },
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
// The console's own token sits in the storage the frame shares with it; the page must not use it.
globalThis.localStorage = dom.window.localStorage;
dom.window.localStorage.setItem('lwy-token', 'primary');
const { createRoot } = await import('react-dom/client');

const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());
const { HOST_TOKEN, getToken, preferHostSession } = await loader.load(
  '/src/hooks/use-api/index.ts',
);
const { useResource } = await loader.load('/src/hooks/use-resource/index.ts');

test('an embedded page that prefers the host reads through host.call, holding no token', async () => {
  preferHostSession();
  assert.equal(getToken(), HOST_TOKEN);
  const seen = [];
  function Probe() {
    seen.push(useResource('/api/worklogs/self'));
    return null;
  }
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(createElement(Probe)));
  await act(async () => new Promise((resolve) => setTimeout(resolve, 0)));
  assert.deepEqual(seen.at(-1).data, { ok: 1 });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].path, '/api/worklogs/self');
  assert.equal(calls[0].init.method, 'GET');
  assert.equal(
    Object.keys(calls[0].init.headers).some((name) => name.toLowerCase() === 'authorization'),
    false,
    'the host attaches the scoped token; the page sends none',
  );
  await act(async () => root.unmount());
});
