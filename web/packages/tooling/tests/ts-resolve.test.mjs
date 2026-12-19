import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';
import { appAliasTarget, resolve } from '@learnwy/tooling/ts-resolve/hooks';

/** A `nextResolve` that knows only `existing` and records every specifier it was asked for. */
function fakeNext(existing) {
  const asked = [];
  const next = async (specifier) => {
    asked.push(specifier);
    if (existing.includes(specifier)) return { url: `file:///${specifier}` };
    throw Object.assign(new Error(`not found: ${specifier}`), { code: 'ERR_MODULE_NOT_FOUND' });
  };
  return { asked, next };
}

test('a specifier that resolves as written is not retried', async () => {
  const { asked, next } = fakeNext(['./a.js']);
  assert.deepEqual(await resolve('./a.js', {}, next), { url: 'file:///./a.js' });
  assert.deepEqual(asked, ['./a.js']);
});

test('an extensionless relative specifier tries .ts, .tsx, /index.ts, /index.tsx in order', async () => {
  const { asked, next } = fakeNext(['./view/index.tsx']);
  assert.deepEqual(await resolve('./view', {}, next), { url: 'file:///./view/index.tsx' });
  assert.deepEqual(asked, [
    './view',
    './view.ts',
    './view.tsx',
    './view/index.ts',
    './view/index.tsx',
  ]);
});

test('bare specifiers and unresolvable relatives keep their original error', async () => {
  const { asked, next } = fakeNext([]);
  await assert.rejects(resolve('left-pad', {}, next), /not found: left-pad$/);
  assert.deepEqual(asked, ['left-pad']);
  await assert.rejects(resolve('../missing', {}, next), /not found: \.\.\/missing$/);
});

test('an error other than not-found is not masked by a retry', async () => {
  const next = async () => {
    throw Object.assign(new Error('bad'), { code: 'ERR_INVALID_MODULE_SPECIFIER' });
  };
  await assert.rejects(resolve('./x', {}, next), /bad/);
});

test('registered, Node loads TypeScript whose relative imports are extensionless', async () => {
  await import('@learnwy/tooling/ts-resolve');
  const { names } = await import('./fixtures/ts-resolve/entry');
  assert.deepEqual(names, ['plain', 'folder', 'helper']);
});

test('a package `imports` specifier is retried with the TypeScript suffixes', async () => {
  const { asked, next } = fakeNext(['#app/view/index.ts']);
  assert.deepEqual(await resolve('#app/view', {}, next), { url: 'file:///#app/view/index.ts' });
  assert.deepEqual(asked, ['#app/view', '#app/view.ts', '#app/view.tsx', '#app/view/index.ts']);
});

test('@/ names a path under the src/ of the importing file’s nearest package', () => {
  const app = new URL('./fixtures/ts-resolve-app/', import.meta.url);
  const parent = new URL('src/page/main.ts', app).href;
  assert.equal(appAliasTarget('@/util/value', parent), new URL('src/util/value', app).href);
  // Other specifiers, and a parent that is not a file, are left as written.
  assert.equal(appAliasTarget('./x', parent), './x');
  assert.equal(appAliasTarget('@/x', 'data:text/javascript,'), '@/x');
  assert.equal(appAliasTarget('@learnwy/ui', parent), '@learnwy/ui');
});

test('registered, Node loads TypeScript that imports through the app alias', async () => {
  await import('@learnwy/tooling/ts-resolve');
  const main = pathToFileURL(
    new URL('./fixtures/ts-resolve-app/src/page/main.ts', import.meta.url).pathname,
  ).href;
  const { loaded } = await import(main);
  assert.equal(loaded, 'from-src');
});
