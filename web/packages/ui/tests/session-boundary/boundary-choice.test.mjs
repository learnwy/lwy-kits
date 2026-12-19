import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// A page's boundary choice: nothing until the daemon's list settles, then the stored choice only
// while it is still a listed boundary of the wanted edition, else the preferred, else the first.
const dom = new JSDOM('<!doctype html><body></body>', {
  pretendToBeVisual: true,
  url: 'http://fixture.invalid/',
});
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createRoot } = await import('react-dom/client');
const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { chooseBoundary, defineStorageKeys, useBoundaryChoice } =
  await loader.load('/src/hooks/index.ts');

const LIST = [
  { boundary: 'base', edition: 'oss' },
  { boundary: 'self', edition: 'personal' },
  { boundary: 'work', edition: 'internal' },
  { boundary: 'work2', edition: 'internal' },
];

test('a stored choice counts only while it is a listed candidate', () => {
  assert.equal(chooseBoundary(LIST, 'self', {}), 'self');
  assert.equal(chooseBoundary(LIST, 'gone', {}), 'base', 'unlisted: the first');
  assert.equal(chooseBoundary(LIST, 'self', { edition: 'internal' }), 'work', 'wrong edition');
  assert.equal(chooseBoundary(LIST, 'work2', { edition: 'internal' }), 'work2');
  assert.equal(chooseBoundary(LIST, null, { edition: 'internal', preferred: 'work2' }), 'work2');
  assert.equal(chooseBoundary(LIST, null, { edition: 'internal', preferred: 'base' }), 'work');
  assert.equal(chooseBoundary(LIST, null, { edition: ['personal', 'internal'] }), 'self');
  assert.equal(chooseBoundary(LIST.slice(0, 2), 'self', { edition: 'internal' }), null);
});

test('useBoundaryChoice is null until the list settles, then drops a stale stored choice', async () => {
  const key = defineStorageKeys({ page: 'fixture-boundary' }).page;
  // A stored boundary of another edition (chosen on another page) must not be shown here.
  window.localStorage.setItem(key, JSON.stringify('self'));
  let answer;
  const realFetch = globalThis.fetch;
  globalThis.fetch = () =>
    new Promise((resolve) => {
      answer = () =>
        resolve(Response.json(LIST.map((b) => ({ id: b.boundary, edition: b.edition }))));
    });
  const seen = [];
  let choose;
  function Page() {
    const choice = useBoundaryChoice(key, { edition: 'internal' });
    seen.push(choice?.boundary ?? null);
    choose = choice?.setBoundary;
    return null;
  }
  const root = createRoot(document.createElement('div'));
  try {
    await act(async () => root.render(createElement(Page)));
    assert.deepEqual([...new Set(seen)], [null], 'nothing is chosen from the placeholder');
    await act(async () => answer());
    assert.equal(seen.at(-1), 'work');
    await act(async () => choose('work2'));
    assert.equal(seen.at(-1), 'work2');
    assert.equal(window.localStorage.getItem(key), JSON.stringify('work2'));
  } finally {
    await act(async () => root.unmount());
    globalThis.fetch = realFetch;
  }
});
