import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { createServer } from 'vite';
import { BoundaryDirectory, parseBoundaries } from '#ui/hooks/use-boundaries/boundary-directory';
import { packagePath } from '#tests/support/package-root.mjs';

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((done, fail) => {
    resolve = done;
    reject = fail;
  });
  return { promise, resolve, reject };
}

const ROWS = [
  { id: 'base', edition: 'oss' },
  { id: 'self', edition: 'personal' },
  { id: 'self', edition: 'personal' },
  { id: 'work' },
];

test('one read serves every consumer and moves from loading to ready', async () => {
  const pending = deferred();
  let reads = 0;
  const directory = new BoundaryDirectory(() => {
    reads += 1;
    return pending.promise;
  });
  const seen = [];
  directory.subscribe(() => seen.push(directory.snapshot().status));
  directory.subscribe(() => {});
  assert.deepEqual(directory.snapshot(), {
    status: 'loading',
    boundaries: [{ boundary: 'base', edition: 'oss' }],
  });
  directory.ensure();
  directory.ensure();
  pending.resolve(Response.json(ROWS));
  await pending.promise;
  await new Promise((done) => setTimeout(done));
  directory.ensure();
  assert.equal(reads, 1);
  assert.deepEqual(seen, ['ready']);
  assert.deepEqual(directory.snapshot(), {
    status: 'ready',
    boundaries: [
      { boundary: 'base', edition: 'oss' },
      { boundary: 'self', edition: 'personal' },
      { boundary: 'work', edition: 'oss' },
    ],
  });
});

test('a failed read reports error with the fallback list and reads again only on retry', async () => {
  const responses = [new Response(null, { status: 503 }), Response.json(ROWS.slice(0, 2))];
  let reads = 0;
  const directory = new BoundaryDirectory(async () => responses[reads++]);
  const seen = [];
  directory.subscribe(() => seen.push(directory.snapshot().status));
  directory.ensure();
  await new Promise((done) => setTimeout(done));
  assert.deepEqual(directory.snapshot(), {
    status: 'error',
    boundaries: [{ boundary: 'base', edition: 'oss' }],
  });
  // Consumers mounting after the failure do not read again (that was a request loop).
  directory.ensure();
  directory.ensure();
  await new Promise((done) => setTimeout(done));
  assert.equal(reads, 1);
  directory.retry();
  await new Promise((done) => setTimeout(done));
  assert.equal(reads, 2);
  assert.deepEqual(seen, ['error', 'loading', 'ready']);
  assert.equal(directory.snapshot().boundaries.length, 2);
});

test('a network failure or malformed body is an error, not a list', async () => {
  for (const load of [
    async () => {
      throw new TypeError('offline');
    },
    async () => Response.json({ id: 'self' }),
  ]) {
    const directory = new BoundaryDirectory(load);
    directory.ensure();
    await new Promise((done) => setTimeout(done));
    assert.equal(directory.snapshot().status, 'error');
  }
  assert.deepEqual(parseBoundaries([]), [{ boundary: 'base', edition: 'oss' }]);
});

test('invalidation rereads, keeps the last list while loading, and drops the stale answer', async () => {
  const first = deferred();
  const second = deferred();
  const queue = [Promise.resolve(Response.json(ROWS.slice(0, 2))), first.promise, second.promise];
  const directory = new BoundaryDirectory(() => queue.shift());
  directory.subscribe(() => {});
  directory.ensure();
  await new Promise((done) => setTimeout(done));
  assert.equal(directory.snapshot().status, 'ready');

  directory.invalidate();
  assert.equal(directory.snapshot().status, 'loading');
  assert.equal(directory.snapshot().boundaries[1].boundary, 'self');
  directory.invalidate();
  second.resolve(Response.json([{ id: 'work', edition: 'internal' }]));
  await new Promise((done) => setTimeout(done));
  first.resolve(Response.json(ROWS));
  await new Promise((done) => setTimeout(done));
  assert.deepEqual(directory.snapshot(), {
    status: 'ready',
    boundaries: [{ boundary: 'work', edition: 'internal' }],
  });
});

// The hook: two mounted consumers share one request, which carries the session token.
const dom = new JSDOM('<!doctype html><body></body>', {
  pretendToBeVisual: true,
  url: 'http://fixture.invalid/',
});
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());

test('useBoundaryList shares one request between consumers and rereads on a token change', async () => {
  const sent = [];
  const realFetch = globalThis.fetch;
  globalThis.fetch = async (url, options) => {
    sent.push({ url, authorization: options.headers.get('Authorization') });
    return Response.json(ROWS.slice(0, 2));
  };
  try {
    window.localStorage.setItem('lwy-token', 'first');
    const { useBoundaryList, setToken } = await loader.load('/src/hooks/index.ts');
    const views = [];
    function Consumer({ name }) {
      const { status, boundaries } = useBoundaryList();
      views.push(`${name}:${status}:${boundaries.map((b) => b.boundary).join(',')}`);
      return null;
    }
    const container = document.createElement('div');
    const root = createRoot(container);
    await act(async () =>
      root.render(
        createElement('div', null, [
          createElement(Consumer, { key: 'shell', name: 'shell' }),
          createElement(Consumer, { key: 'page', name: 'page' }),
        ]),
      ),
    );
    assert.deepEqual(sent, [{ url: '/api/boundaries', authorization: 'Bearer first' }]);
    assert.ok(views.includes('shell:loading:base'));
    assert.equal(views.at(-1), 'page:ready:base,self');

    await act(async () => setToken('second'));
    assert.equal(sent.length, 2);
    assert.equal(sent[1].authorization, 'Bearer second');
    assert.equal(views.at(-1), 'page:ready:base,self');
    // The reread shows the previous context's list, not the base-only placeholder.
    assert.ok(views.includes('page:loading:base,self'));
    await act(async () => root.unmount());
  } finally {
    globalThis.fetch = realFetch;
  }
});
