import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { createServer } from 'vite';

// The browser adapters read `window` when they connect. Each test installs stand-in windows with
// just what the adapters touch (parent, postMessage, message listeners), so the source and origin
// checks are exercised without a browser.
const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());
const { HOST_PROTOCOL, OPAQUE_ORIGIN, connectHost, hostPresence, isFramed, serveHostInIframe } =
  await loader.load('/src/index.ts');

function fakeWindow(name) {
  const listeners = new Set();
  const win = {
    name,
    posted: [],
    addEventListener: (type, listener) => type === 'message' && listeners.add(listener),
    removeEventListener: (type, listener) => type === 'message' && listeners.delete(listener),
    /** Deliver a message to this window's listeners as if `source` at `origin` posted it. */
    receive(data, source, origin) {
      for (const listener of [...listeners]) listener({ data, source, origin });
    },
    postMessage(data, target) {
      win.posted.push({ data, target });
    },
  };
  return win;
}

function installWindow(win) {
  Object.defineProperty(globalThis, 'window', { value: win, configurable: true });
}

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test('a framed page posts to its parent with target * and accepts replies only from the parent', async () => {
  const parent = fakeWindow('app');
  const page = fakeWindow('page');
  page.parent = parent;
  installWindow(page);
  assert.equal(isFramed(), true);
  const host = connectHost({ timeoutMs: 200 });
  const reply = host.presentation();
  assert.equal(parent.posted.length, 1);
  const { data: request, target } = parent.posted[0];
  assert.equal(target, '*', 'an opaque-origin page cannot name the web app origin');
  assert.equal(request.method, 'presentation');
  const answer = (result) => ({
    lwyHost: HOST_PROTOCOL,
    kind: 'reply',
    id: request.id,
    ok: true,
    result,
  });
  // Another window (a sibling frame, a popup) answering first is ignored.
  page.receive(answer({ mode: 'forged' }), fakeWindow('other'), 'http://daemon.invalid');
  page.receive(answer({ mode: 'dark' }), parent, 'http://daemon.invalid');
  assert.deepEqual(await reply, { mode: 'dark' });
  host.close();
});

test('a top-level page has no host', () => {
  const page = fakeWindow('page');
  page.parent = page;
  installWindow(page);
  assert.equal(isFramed(), false);
  assert.throws(() => connectHost(), /not embedded/);
});

test('hostPresence names what hosts a window: a native bridge first, then a parent, else none', () => {
  const topLevel = fakeWindow('page');
  topLevel.parent = topLevel;
  assert.equal(hostPresence(topLevel), 'none');
  const framed = fakeWindow('page');
  framed.parent = fakeWindow('app');
  assert.equal(hostPresence(framed), 'framed');
  const native = fakeWindow('page');
  native.parent = native;
  native.webkit = { messageHandlers: { lwyHost: { postMessage() {} } } };
  assert.equal(hostPresence(native), 'native');
  const nativeFramed = fakeWindow('page');
  nativeFramed.parent = fakeWindow('app');
  nativeFramed.webkit = { messageHandlers: { lwyHost: { postMessage() {} } } };
  assert.equal(hostPresence(nativeFramed), 'native');
  const otherHandler = fakeWindow('page');
  otherHandler.parent = otherHandler;
  otherHandler.webkit = { messageHandlers: { somethingElse: {} } };
  assert.equal(hostPresence(otherHandler), 'none');
  const guarded = fakeWindow('page');
  Object.defineProperty(guarded, 'parent', {
    get() {
      throw new Error('cross-origin');
    },
  });
  assert.equal(hostPresence(guarded), 'framed');
});

test('the shell answers only its sandboxed frame, at the opaque origin, with target *', async () => {
  const shell = fakeWindow('app');
  const frameWindow = fakeWindow('frame');
  installWindow(shell);
  const calls = [];
  const served = serveHostInIframe(
    Object.assign(new EventTarget(), { contentWindow: frameWindow }),
    {
      presentation: () => ({ mode: 'light' }),
      call: async (path) => {
        calls.push(path);
        return { status: 200, headers: {}, body: '' };
      },
    },
    OPAQUE_ORIGIN,
  );
  const request = (id) => ({
    lwyHost: HOST_PROTOCOL,
    kind: 'request',
    id,
    method: 'call',
    args: [`/api/x/${id}`],
  });
  shell.receive(request(1), fakeWindow('other'), OPAQUE_ORIGIN);
  // The frame navigated away from its sandboxed document: its origin is no longer opaque.
  shell.receive(request(2), frameWindow, 'https://elsewhere.invalid');
  shell.receive(request(3), frameWindow, 'http://daemon.invalid');
  shell.receive(request(4), frameWindow, OPAQUE_ORIGIN);
  await tick();
  assert.deepEqual(calls, ['/api/x/4']);
  assert.equal(frameWindow.posted.length, 1);
  assert.equal(frameWindow.posted[0].target, '*');
  assert.equal(frameWindow.posted[0].data.id, 4);
  served.emit({ type: 'store.changed' });
  assert.equal(frameWindow.posted.at(-1).target, '*');
  served.close();
});

test('a same-origin frame is still served at its named origin', async () => {
  const shell = fakeWindow('app');
  const frameWindow = fakeWindow('frame');
  installWindow(shell);
  serveHostInIframe(
    Object.assign(new EventTarget(), { contentWindow: frameWindow }),
    { presentation: () => ({ mode: 'light' }) },
    'http://daemon.invalid',
  );
  const message = {
    lwyHost: HOST_PROTOCOL,
    kind: 'request',
    id: 1,
    method: 'presentation',
    args: [],
  };
  shell.receive(message, frameWindow, OPAQUE_ORIGIN);
  shell.receive(message, frameWindow, 'http://daemon.invalid');
  await tick();
  assert.equal(frameWindow.posted.length, 1);
  assert.equal(frameWindow.posted[0].target, 'http://daemon.invalid');
});

test('new-document requests posted before load survive that load and retire the old document', async () => {
  const shell = fakeWindow('shell');
  installWindow(shell);
  const frameWindow = fakeWindow('frame');
  const frame = Object.assign(new EventTarget(), { contentWindow: frameWindow });
  let oldSignal;
  let release;
  const served = serveHostInIframe(
    frame,
    {
      call: async (path, _init, context) => {
        if (path === '/api/old') {
          oldSignal = context.signal;
          return await new Promise((resolve) => {
            release = resolve;
          });
        }
        return { status: 200, headers: {}, body: 'current' };
      },
    },
    OPAQUE_ORIGIN,
  );
  const request = (key, path) =>
    shell.receive(
      {
        lwyHost: HOST_PROTOCOL,
        kind: 'request',
        id: 1,
        callKey: key,
        method: 'call',
        args: [path, {}],
      },
      frameWindow,
      OPAQUE_ORIGIN,
    );
  request('old:1', '/api/old');
  frame.dispatchEvent(new Event('load'));
  assert.equal(oldSignal.aborted, false);
  request('new:1', '/api/new');
  frame.dispatchEvent(new Event('load'));
  assert.equal(oldSignal.aborted, true);
  await tick();
  assert.equal(
    frameWindow.posted.some(
      ({ data }) => data.callKey === 'new:1' && data.result?.body === 'current',
    ),
    true,
  );
  release({ status: 200, headers: {}, body: 'obsolete' });
  await tick();
  assert.equal(
    frameWindow.posted.some(({ data }) => data.callKey === 'old:1'),
    false,
  );
  served.close();
});

test('hosted calls use cryptographic random bytes when randomUUID is unavailable', async () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'crypto');
  let draws = 0;
  Object.defineProperty(globalThis, 'crypto', {
    configurable: true,
    value: {
      getRandomValues(bytes) {
        draws++;
        bytes.fill(draws);
        return bytes;
      },
    },
  });
  const parent = fakeWindow('http-parent');
  const page = fakeWindow('http-page');
  page.parent = parent;
  installWindow(page);
  try {
    const keys = [];
    for (const path of ['/api/one', '/api/two']) {
      const host = connectHost();
      const result = host.call(path);
      const request = parent.posted.at(-1).data;
      keys.push(request.callKey);
      assert.match(request.callKey, /^[0-9a-f]{32}:1$/);
      page.receive(
        {
          lwyHost: HOST_PROTOCOL,
          kind: 'reply',
          id: request.id,
          callKey: request.callKey,
          ok: true,
          result: { status: 200, headers: {}, body: path },
        },
        parent,
        'http://insecure.test',
      );
      assert.equal((await result).body, path);
      host.close();
    }
    assert.notEqual(keys[0], keys[1]);
    assert.equal(draws, 2);
  } finally {
    Object.defineProperty(globalThis, 'crypto', original);
  }
});

test('missing or failed cryptographic entropy rejects daemon calls without sending a weak identity', async () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'crypto');
  for (const crypto of [
    {},
    {
      getRandomValues() {
        throw new Error('synthetic entropy unavailable');
      },
    },
  ]) {
    Object.defineProperty(globalThis, 'crypto', { configurable: true, value: crypto });
    const parent = fakeWindow('parent');
    const page = fakeWindow('page');
    page.parent = parent;
    installWindow(page);
    try {
      const host = connectHost();
      await assert.rejects(host.call('/api/private'), /invalid host call identity/);
      assert.deepEqual(parent.posted, []);
      host.close();
    } finally {
      Object.defineProperty(globalThis, 'crypto', original);
    }
  }
});
