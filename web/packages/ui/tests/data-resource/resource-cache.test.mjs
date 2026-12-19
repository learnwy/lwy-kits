import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// The read cache against a scripted daemon: a revisit shows the last answer before the network
// answers and then replaces it, a failed refetch keeps it, and a token change empties it.
const dom = new JSDOM('<!doctype html><body></body>', { url: 'http://localhost/page' });
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node', 'localStorage']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

/** The scripted daemon: `/api/board` answers `answer()` once `gate` opens. */
let gate = Promise.resolve();
let answer = () => Response.json({});
globalThis.fetch = async (url) => {
  await gate;
  return url === '/api/board' ? answer() : new Response('', { status: 404 });
};
/** Holds the next answers until the returned function is called. */
function hold() {
  let open;
  gate = new Promise((resolve) => {
    open = resolve;
  });
  return () => act(async () => open());
}

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { useResource, createResourceCache } = await loader.load('/src/hooks/use-resource/index.ts');
const { setToken } = await loader.load('/src/hooks/use-api/index.ts');

const seen = [];
function Probe() {
  seen.push(useResource('/api/board'));
  return null;
}
async function visit() {
  seen.length = 0;
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(createElement(Probe)));
  return () => act(async () => root.unmount());
}
const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 0)));
const view = (read) => ({
  data: read.data,
  stale: read.stale,
  loading: read.loading,
  failed: read.failure !== null,
});

test('a revisit shows the cached answer at once, then the newer answer', async () => {
  answer = () => Response.json({ version: 1 });
  let leave = await visit();
  await settle();
  assert.deepEqual(view(seen.at(-1)), {
    data: { version: 1 },
    stale: false,
    loading: false,
    failed: false,
  });
  await leave();

  const open = hold();
  answer = () => Response.json({ version: 2 });
  leave = await visit();
  // Before the network answers: the last answer, marked stale, with the read in flight.
  assert.deepEqual(view(seen[0]), {
    data: { version: 1 },
    stale: true,
    loading: true,
    failed: false,
  });
  assert.deepEqual(view(seen.at(-1)), {
    data: { version: 1 },
    stale: true,
    loading: true,
    failed: false,
  });
  await open();
  await settle();
  assert.deepEqual(view(seen.at(-1)), {
    data: { version: 2 },
    stale: false,
    loading: false,
    failed: false,
  });
  await leave();
});

test('a failed refetch keeps the cached answer and reports the failure', async () => {
  answer = () => Response.json({ code: 'internal', message: 'boom' }, { status: 500 });
  const leave = await visit();
  assert.deepEqual(seen[0].data, { version: 2 });
  await settle();
  assert.deepEqual(view(seen.at(-1)), {
    data: { version: 2 },
    stale: true,
    loading: false,
    failed: true,
  });
  assert.equal(seen.at(-1).failure.code, 'internal');
  await leave();
});

test('a token change empties the cache', async () => {
  await act(async () => setToken('another-token'));
  const open = hold();
  answer = () => Response.json({ version: 3 });
  const leave = await visit();
  assert.deepEqual(view(seen[0]), { data: null, stale: false, loading: true, failed: false });
  await open();
  await settle();
  assert.deepEqual(seen.at(-1).data, { version: 3 });
  await leave();
});

test('the cache is keyed by boundary and path, and keeps only its newest answers', () => {
  const cache = createResourceCache(2);
  cache.set('t', 'self', '/api/a', 1);
  assert.equal(cache.get('t', 'work', '/api/a'), undefined);
  cache.set('t', 'self', '/api/b', 2);
  cache.set('t', 'self', '/api/c', 3);
  assert.equal(cache.get('t', 'self', '/api/a'), undefined, 'the oldest answer went first');
  assert.equal(cache.get('t', 'self', '/api/c'), 3);
  assert.equal(cache.get('u', 'self', '/api/c'), undefined, 'another session sees nothing');
  assert.equal(
    cache.get('t', 'self', '/api/c'),
    undefined,
    'and the first session’s answers are gone',
  );
});
