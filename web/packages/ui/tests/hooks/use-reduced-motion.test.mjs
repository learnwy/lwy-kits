import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { act, load, mount } from '#tests/support/dom.mjs';

// The reduced-motion preference: an injected store a test drives, and the browser's media query
// through a fake `matchMedia` (jsdom has none, which reads as full motion).
const { browserMotion, useReducedMotion } = await load('/src/hooks/use-reduced-motion/index.ts');

function Motion({ preference }) {
  return h('output', null, useReducedMotion(preference) ? 'reduced' : 'full');
}
const shown = (view) => view.container.querySelector('output').textContent;

test('an injected preference is read and followed while the page is open', async () => {
  let reduced = false;
  const listeners = new Set();
  const preference = {
    reduced: () => reduced,
    subscribe: (onChange) => {
      listeners.add(onChange);
      return () => listeners.delete(onChange);
    },
  };
  const view = await mount(h(Motion, { preference }));
  assert.equal(shown(view), 'full');
  reduced = true;
  await act(async () => {
    for (const listener of listeners) listener();
  });
  assert.equal(shown(view), 'reduced');
  await view.unmount();
  assert.equal(listeners.size, 0, 'unmounting unsubscribes');
});

test('the browser preference follows prefers-reduced-motion, and is full motion without matchMedia', async (t) => {
  assert.equal(browserMotion.reduced(), false, 'no matchMedia reads as full motion');
  assert.equal(typeof browserMotion.subscribe(() => {})(), 'undefined');

  const media = new window.EventTarget();
  media.matches = true;
  const queries = [];
  window.matchMedia = (query) => {
    queries.push(query);
    return media;
  };
  t.after(() => delete window.matchMedia);
  const view = await mount(h(Motion));
  assert.equal(shown(view), 'reduced');
  assert.ok(queries.every((query) => query === '(prefers-reduced-motion: reduce)'));
  media.matches = false;
  await act(async () => media.dispatchEvent(new window.Event('change')));
  assert.equal(shown(view), 'full');
  await view.unmount();
});
