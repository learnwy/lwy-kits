import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  parsePresentationHint,
  preferenceChoices,
  preferenceDefaults,
  resolveLocale,
} from '@learnwy/presentation';
import { createPreferenceStore } from '#ui/hooks/use-preferences/preferences';
import { readStorageValue, stringList } from '#ui/hooks/use-local-storage/storage-value';
import { kitStorageKeys } from '#ui/hooks/use-local-storage/storage-keys';

test('the kit stores under the key strings people already have saved', () => {
  // Renaming one orphans every saved token or preference, so each string is pinned here.
  assert.deepEqual(kitStorageKeys, {
    token: 'lwy-token',
    theme: 'lwy-theme',
    palette: 'lwy-palette',
    layout: 'lwy-layout',
    language: 'lwy-language',
    region: 'lwy-region',
    timeZone: 'lwy-time-zone',
    currency: 'lwy-currency',
    measurement: 'lwy-measurement',
    temperature: 'lwy-temperature',
    hourCycle: 'lwy-hour-cycle',
    weekStart: 'lwy-week-start',
  });
});

function storage(initial = {}) {
  const values = new Map(Object.entries(initial));
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => values.set(key, value),
  };
}

test('invalid preferences are rejected individually and valid legacy appearance survives', () => {
  const store = createPreferenceStore(
    storage({
      'lwy-theme': '"dark"',
      'lwy-layout': '[]',
      'lwy-palette': '"unknown"',
      'lwy-language': 'null',
    }),
  );
  assert.deepEqual(store.getSnapshot(), { ...preferenceDefaults, mode: 'dark' });
  store.set('palette', '__proto__');
  assert.equal(store.getSnapshot().palette, 'cobalt');
});

test('every palette persists independently of the appearance mode', () => {
  const disk = storage();
  const store = createPreferenceStore(disk);
  for (const mode of preferenceChoices.mode) {
    store.set('mode', mode);
    for (const palette of preferenceChoices.palette) {
      store.set('palette', palette);
      assert.equal(disk.getItem('lwy-palette'), JSON.stringify(palette));
      assert.deepEqual(createPreferenceStore(disk).getSnapshot(), {
        ...preferenceDefaults,
        mode,
        palette,
      });
    }
  }
});

test('stored palettes and embedded hints resolve legacy names on read', () => {
  for (const [legacy, palette] of [
    ['tide', 'aurora'],
    ['slate', 'classic'],
    ['plum', 'nebula'],
  ]) {
    const disk = storage({ 'lwy-palette': JSON.stringify(legacy) });
    assert.equal(createPreferenceStore(disk).getSnapshot().palette, palette);
    assert.equal(disk.getItem('lwy-palette'), JSON.stringify(legacy));
    const hint = parsePresentationHint(`?embedded=1&palette=${legacy}`);
    assert.deepEqual(hint, { palette });
    assert.equal(
      createPreferenceStore(undefined, { palette: legacy }).getSnapshot().palette,
      palette,
    );
  }
});

test('preferences notify all consumers, persist, refresh other windows and release subscriptions', () => {
  const disk = storage();
  const store = createPreferenceStore(disk);
  const observed = [];
  const stop = store.subscribe(() => observed.push(store.getSnapshot()));
  store.set('language', 'zh-CN');
  store.set('layout', 'focus');
  assert.equal(createPreferenceStore(disk).getSnapshot().layout, 'focus');
  disk.setItem('lwy-palette', '"plum"');
  store.refresh();
  assert.equal(observed.length, 3);
  assert.equal(store.getSnapshot().palette, 'nebula');
  stop();
  store.set('mode', 'light');
  assert.equal(observed.length, 3);
});

test('blocked storage still supports in-memory choices', () => {
  const store = createPreferenceStore({
    getItem() {
      throw Error('blocked');
    },
    setItem() {
      throw Error('blocked');
    },
  });
  store.set('palette', 'emerald');
  assert.equal(store.getSnapshot().palette, 'emerald');
});

test('an embedded hint overrides stored preferences without ever writing storage', () => {
  const writes = [];
  const values = new Map([
    ['lwy-theme', '"light"'],
    ['lwy-palette', '"cobalt"'],
    ['lwy-layout', '"focus"'],
    ['lwy-language', '"en"'],
  ]);
  const disk = {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => {
      writes.push([key, value]);
      values.set(key, value);
    },
  };
  const store = createPreferenceStore(
    disk,
    parsePresentationHint('?embedded=1&mode=dark&palette=tide&lang=zh-CN'),
  );
  assert.deepEqual(store.getSnapshot(), {
    ...preferenceDefaults,
    mode: 'dark',
    palette: 'aurora',
    layout: 'focus',
    language: 'zh-CN',
  });
  store.set('palette', 'nebula');
  store.set('layout', 'workspace');
  assert.equal(store.getSnapshot().palette, 'nebula');
  assert.equal(store.getSnapshot().layout, 'workspace');
  assert.deepEqual(writes, []);
  // Another window (such as the host) changing storage cannot undo the hint or the document's own choice.
  values.set('lwy-theme', '"light"');
  values.set('lwy-palette', '"slate"');
  values.set('lwy-language', '"en"');
  store.refresh();
  assert.deepEqual(store.getSnapshot(), {
    ...preferenceDefaults,
    mode: 'dark',
    palette: 'nebula',
    layout: 'workspace',
    language: 'zh-CN',
  });
  // A later document without the hint still sees the user's stored choices.
  assert.deepEqual(createPreferenceStore(disk).getSnapshot(), {
    ...preferenceDefaults,
    mode: 'light',
    palette: 'classic',
    layout: 'focus',
    language: 'en',
  });
});

test('an embedded document without hint values keeps stored values but stays read-only', () => {
  const disk = storage({ 'lwy-palette': '"tide"' });
  const store = createPreferenceStore(disk, parsePresentationHint('?embedded=1&palette=neon'));
  assert.equal(store.getSnapshot().palette, 'aurora');
  store.set('mode', 'dark');
  assert.equal(disk.getItem('lwy-theme'), null);
});

test('language follows explicit choice or system', () => {
  assert.equal(resolveLocale('system', 'zh-Hans-CN'), 'zh-CN');
  assert.equal(resolveLocale('en', 'zh-CN'), 'en');
  assert.equal(resolveLocale('system', 'fr'), 'en');
});

test('stored primitive and favorite data cannot change the declared value shape', () => {
  const disk = storage({
    boundary: '{"secret":1}',
    favorites: '[1, "a"]',
    ok: '["a", "b"]',
    desc: 'false',
  });
  assert.equal(readStorageValue(disk, 'boundary', 'base'), 'base');
  assert.deepEqual(readStorageValue(disk, 'favorites', [], stringList), []);
  assert.deepEqual(readStorageValue(disk, 'ok', [], stringList), ['a', 'b']);
  assert.equal(readStorageValue(disk, 'desc', true), false);
});
