import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// reader.ts imports its sibling without an extension, so it loads through Vite.
const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const {
  applyPresentationHint,
  hintedLocale,
  readerLocale,
  startReaderPresentation,
  startStandaloneTheme,
} = await loader.load('/src/reader.ts');

/** An in-memory `Storage`; `failing` makes every access throw like a blocked origin. */
function storage(entries = {}, failing = false) {
  const map = new Map(Object.entries(entries));
  return {
    map,
    getItem(key) {
      if (failing) throw new Error('blocked');
      return map.get(key) ?? null;
    },
    setItem(key, value) {
      if (failing) throw new Error('blocked');
      map.set(key, value);
    },
  };
}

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
  applyPresentationHint(root, { mode: 'dark', palette: 'aurora' });
  assert.deepEqual(root.dataset, { theme: 'dark', palette: 'aurora' });
  applyPresentationHint(root, { mode: 'system' });
  assert.deepEqual(root.dataset, { palette: 'aurora' });
});

test('an unhinted document keeps the system appearance and its own palette', () => {
  const root = element({ theme: 'dark', palette: 'nebula' });
  applyPresentationHint(root, null);
  assert.deepEqual(root.dataset, { palette: 'nebula' });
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
    { hint: { mode: 'dark', palette: 'aurora', language: 'zh-CN' }, locale: 'zh-CN' },
  );
  assert.deepEqual(root.dataset, { theme: 'dark', palette: 'aurora' });
  const plain = element();
  assert.deepEqual(startReaderPresentation(plain, '?mode=dark&lang=zh-CN', 'en'), {
    hint: null,
    locale: undefined,
  });
  assert.deepEqual(plain.dataset, {});
});

test('a reader takes its language from the host hint, else the stored global language', () => {
  const zh = storage({ 'lwy-language': '"zh-CN"' });
  // Embedded: the hint decides, and storage is not consulted.
  assert.equal(readerLocale({ language: 'en' }, zh, 'zh-CN'), 'en');
  assert.equal(readerLocale({}, zh, 'en-US'), 'en');
  // Standalone: the web app's stored global language on this origin.
  assert.equal(readerLocale(null, zh, 'en-US'), 'zh-CN');
  // Nothing valid stored, unreadable storage, or none: the platform language.
  for (const store of [
    storage(),
    storage({ 'lwy-language': 'not json' }),
    storage({ 'lwy-language': '"fr"' }),
    storage({}, true),
    undefined,
  ]) {
    assert.equal(readerLocale(null, store, 'zh-Hans-CN'), 'zh-CN');
  }
});

test('a standalone reader applies its stored choice and keeps each change', () => {
  const store = storage({ 'reader.mode': 'dark' });
  const root = element({ palette: 'nebula' });
  const theme = startStandaloneTheme(root, store, 'reader.mode');
  assert.equal(theme.mode, 'dark');
  assert.deepEqual(root.dataset, { theme: 'dark', palette: 'nebula' });
  theme.set('light');
  assert.deepEqual(root.dataset, { theme: 'light', palette: 'nebula' });
  assert.equal(store.map.get('reader.mode'), 'light');
  theme.set('system');
  assert.equal(theme.mode, 'system');
  assert.deepEqual(root.dataset, { palette: 'nebula' });
  assert.equal(store.map.get('reader.mode'), 'system');
  // A second page with the same storage starts from the stored choice.
  assert.equal(startStandaloneTheme(element(), store, 'reader.mode').mode, 'system');
});

test('a standalone reader with nothing valid stored, or no storage, follows the system', () => {
  for (const store of [storage(), storage({ 'reader.mode': 'sepia' }), undefined]) {
    const root = element({ theme: 'dark' });
    assert.equal(startStandaloneTheme(root, store, 'reader.mode').mode, 'system');
    assert.deepEqual(root.dataset, {});
  }
});

test('blocked storage never breaks the reader; the choice still applies to the page', () => {
  const root = element();
  const theme = startStandaloneTheme(root, storage({}, true), 'reader.mode');
  assert.equal(theme.mode, 'system');
  theme.set('dark');
  assert.equal(theme.mode, 'dark');
  assert.deepEqual(root.dataset, { theme: 'dark' });
});

test('each reader keeps its own key', () => {
  const store = storage({ 'a.mode': 'dark', 'b.mode': 'light' });
  assert.equal(startStandaloneTheme(element(), store, 'a.mode').mode, 'dark');
  assert.equal(startStandaloneTheme(element(), store, 'b.mode').mode, 'light');
});
