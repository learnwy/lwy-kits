import assert from 'node:assert/strict';
import { test } from 'node:test';
import { resolve } from '@lwy/tooling/ts-resolve/hooks';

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
  await import('@lwy/tooling/ts-resolve');
  const { names } = await import('./fixtures/ts-resolve/entry');
  assert.deepEqual(names, ['plain', 'folder', 'helper']);
});
