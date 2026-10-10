import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@lwy/tooling/ssr-loader';
import { createServer } from 'vite';

// reader.ts imports its sibling without an extension, so it loads through Vite.
const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../', import.meta.url)),
});
after(() => loader.close());
const { applyPresentationHint, hintedLocale, startReaderPresentation } =
  await loader.load('/src/reader.ts');

/** The part of an `HTMLElement` the bootstrap touches. */
function element(dataset = {}) {
  return {
    dataset: { ...dataset },
    removeAttribute(name) {
      delete this.dataset[name.replace(/^data-/, '')];
    },
  };
}

test('an explicit mode and palette become data attributes; system mode leaves the theme to CSS', () => {
  const root = element({ theme: 'light' });
  applyPresentationHint(root, { mode: 'dark', palette: 'tide' });
  assert.deepEqual(root.dataset, { theme: 'dark', palette: 'tide' });
  applyPresentationHint(root, { mode: 'system' });
  assert.deepEqual(root.dataset, { palette: 'tide' });
});

test('an unhinted document keeps the system appearance and its own palette', () => {
  const root = element({ theme: 'dark', palette: 'plum' });
  applyPresentationHint(root, null);
  assert.deepEqual(root.dataset, { palette: 'plum' });
});

test('the hinted locale resolves system against the platform and is absent without a hint', () => {
  assert.equal(hintedLocale({ language: 'zh-CN' }, 'en-US'), 'zh-CN');
  assert.equal(hintedLocale({ language: 'en' }, 'zh-CN'), 'en');
  assert.equal(hintedLocale({ language: 'system' }, 'zh-Hans'), 'zh-CN');
  assert.equal(hintedLocale({ language: 'system' }, 'fr'), 'en');
  assert.equal(hintedLocale({ mode: 'dark' }, 'zh-CN'), undefined);
  assert.equal(hintedLocale(null, 'zh-CN'), undefined);
});

test('starting a reader parses, applies, and reports the hint in one step', () => {
  const root = element();
  assert.deepEqual(
    startReaderPresentation(root, '?embedded=1&mode=dark&palette=tide&lang=zh-CN', 'en'),
    { hint: { mode: 'dark', palette: 'tide', language: 'zh-CN' }, locale: 'zh-CN' },
  );
  assert.deepEqual(root.dataset, { theme: 'dark', palette: 'tide' });
  const plain = element();
  assert.deepEqual(startReaderPresentation(plain, '?mode=dark&lang=zh-CN', 'en'), {
    hint: null,
    locale: undefined,
  });
  assert.deepEqual(plain.dataset, {});
});
