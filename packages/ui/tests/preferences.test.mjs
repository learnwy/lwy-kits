import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createPreferenceStore, preferenceDefaults, resolveLocale } from '../packages/ui/src/hooks/use-preferences/preferences.ts';
import { translate } from '../packages/ui/src/hooks/use-i18n/translate.ts';
import { readStorageValue, stringList } from '../packages/ui/src/hooks/use-local-storage/storage-value.ts';

function storage(initial = {}) { const values = new Map(Object.entries(initial)); return { getItem: key => values.get(key) ?? null, setItem: (key, value) => values.set(key, value) }; }

test('invalid preferences are rejected individually and valid legacy appearance survives', () => {
  const store = createPreferenceStore(storage({ 'lwy-theme': '"dark"', 'lwy-layout': '[]', 'lwy-palette': '"unknown"', 'lwy-language': 'null' }));
  assert.deepEqual(store.getSnapshot(), { ...preferenceDefaults, mode: 'dark' });
  store.set('palette', '__proto__');
  assert.equal(store.getSnapshot().palette, 'cobalt');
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
  assert.equal(store.getSnapshot().palette, 'plum');
  stop();
  store.set('mode', 'light');
  assert.equal(observed.length, 3);
});

test('blocked storage still supports in-memory choices', () => {
  const store = createPreferenceStore({ getItem() { throw Error('blocked'); }, setItem() { throw Error('blocked'); } });
  store.set('palette', 'tide');
  assert.equal(store.getSnapshot().palette, 'tide');
});

test('language follows explicit choice or system, interpolates and preserves unknown content', () => {
  assert.equal(resolveLocale('system', 'zh-Hans-CN'), 'zh-CN');
  assert.equal(resolveLocale('en', 'zh-CN'), 'en');
  assert.equal(resolveLocale('system', 'fr'), 'en');
  const dictionary = { '{count} items': '{count} 项' };
  assert.equal(translate('zh-CN', dictionary, '{count} items', { count: 7 }), '7 项');
  assert.equal(translate('en', dictionary, '{count} items', { count: 7 }), '7 items');
  assert.equal(translate('zh-CN', dictionary, 'User owned text'), 'User owned text');
  assert.equal(translate('zh-CN', dictionary, 'toString'), 'toString');
  assert.equal(translate('zh-CN', dictionary, '__proto__'), '__proto__');
  assert.equal(translate('en', dictionary, '{toString}', {}), '{toString}');
});

test('stored primitive and favorite data cannot change the declared value shape', () => {
  const disk = storage({ boundary: '{"secret":1}', favorites: '[1, "a"]', ok: '["a", "b"]', desc: 'false' });
  assert.equal(readStorageValue(disk, 'boundary', 'base'), 'base');
  assert.deepEqual(readStorageValue(disk, 'favorites', [], stringList), []);
  assert.deepEqual(readStorageValue(disk, 'ok', [], stringList), ['a', 'b']);
  assert.equal(readStorageValue(disk, 'desc', true), false);
});
