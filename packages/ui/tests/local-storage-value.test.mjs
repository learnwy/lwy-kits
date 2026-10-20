import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act, createElement } from 'react';
import { load, mount } from './support/dom.mjs';

// A top-level page keeps its values in `localStorage`; reading must never replace what is there.
const values = new Map();
const writes = [];
Object.defineProperty(window, 'localStorage', {
  configurable: true,
  value: {
    getItem: (key) => (values.has(key) ? values.get(key) : null),
    setItem: (key, value) => {
      writes.push([key, value]);
      values.set(key, String(value));
    },
    removeItem: (key) => values.delete(key),
  },
});

const { defineStorageKeys, PageStoreContext, useLocalStorageValue } = await load(
  '/src/hooks/use-local-storage/index.ts',
);
const keys = defineStorageKeys({ draft: 'lwy-fixture-draft' });

test('mounting never overwrites a stored value, even one that does not parse; setting writes it', async () => {
  values.set('lwy-fixture-draft', '{not json');
  let seen;
  let set;
  function Probe() {
    const [value, setValue, loaded] = useLocalStorageValue(keys.draft, 'initial');
    seen = { value, loaded };
    set = setValue;
    return null;
  }
  const view = await mount(createElement(Probe));
  // Unreadable text reads as the initial value and stays stored as it was.
  assert.deepEqual(seen, { value: 'initial', loaded: true });
  assert.deepEqual(writes, []);
  assert.equal(values.get('lwy-fixture-draft'), '{not json');
  // Only a value the page sets is written.
  await act(async () => set('typed'));
  assert.deepEqual(writes, [['lwy-fixture-draft', '"typed"']]);
  assert.equal(seen.value, 'typed');
  await view.unmount();
});

test('under a provided page store the value is read from and written to that store only', async () => {
  writes.length = 0;
  const stored = new Map([['lwy-fixture-draft', 'from the host']]);
  const store = {
    get: async (key) => stored.get(key),
    set: async (key, value) => {
      stored.set(key, value);
    },
  };
  let seen;
  let set;
  function Probe() {
    const [value, setValue, loaded] = useLocalStorageValue(keys.draft, 'initial');
    seen = { value, loaded };
    set = setValue;
    return null;
  }
  const view = await mount(
    createElement(PageStoreContext.Provider, { value: store }, createElement(Probe)),
  );
  await act(async () => undefined);
  assert.deepEqual(seen, { value: 'from the host', loaded: true });
  await act(async () => set('typed'));
  assert.equal(stored.get('lwy-fixture-draft'), 'typed');
  assert.deepEqual(writes, [], 'localStorage is never touched under a page store');
  await view.unmount();
});
