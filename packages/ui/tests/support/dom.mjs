// A jsdom window as the global DOM for the kit's behavior tests, with React's act environment,
// the SSR loader for the kit's TypeScript sources, and the helpers the tests share. jsdom has no
// HTMLDialogElement.showModal/close, so this adds the minimal open/close behavior they need.
import { after } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act } from 'react';
import { createServer } from 'vite';

const dom = new JSDOM('<!doctype html><body></body>', { pretendToBeVisual: true });
for (const name of [
  'window',
  'document',
  'navigator',
  'HTMLElement',
  'Node',
  'Event',
  'KeyboardEvent',
]) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const dialogPrototype = dom.window.HTMLDialogElement.prototype;
dialogPrototype.showModal = function showModal() {
  this.setAttribute('open', '');
};
dialogPrototype.close = function close() {
  this.removeAttribute('open');
  this.dispatchEvent(new dom.window.Event('close'));
};

// React DOM detects input-event support from the global document when it loads, so it loads
// only after the window is in place (a static import would run first and pick the IE fallback).
const { createRoot } = await import('react-dom/client');

const loader = await createSsrLoader({
  createServer,
  root: fileURLToPath(new URL('../../', import.meta.url)),
});
after(() => loader.close());

/** Loads a kit source module through Vite's SSR transform. */
export const load = (path) => loader.load(path);

export async function mount(element) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(element));
  return {
    container,
    rerender: (next) => act(async () => root.render(next)),
    unmount: async () => {
      await act(async () => root.unmount());
      container.remove();
    },
  };
}

/** Sets a form control's value the way typing does, so React sees the change. */
export async function type(control, value) {
  const prototype = Object.getPrototypeOf(control);
  const setter = Object.getOwnPropertyDescriptor(prototype, 'value').set;
  await act(async () => {
    setter.call(control, value);
    control.dispatchEvent(new dom.window.Event('input', { bubbles: true }));
  });
}

export async function click(element) {
  await act(async () => element.click());
}

/** Fires an event that does not bubble on `target` (e.g. a dialog's `cancel`). */
export async function fire(target, name) {
  await act(async () => {
    target.dispatchEvent(new dom.window.Event(name, { cancelable: true }));
  });
}

/** The accessible name from aria-labelledby, aria-label, or a label element, else the text. */
export function accessibleName(element) {
  const ids = element.getAttribute('aria-labelledby');
  if (ids) {
    return ids
      .split(' ')
      .map((id) => document.getElementById(id)?.textContent ?? '')
      .join(' ');
  }
  const label = element.getAttribute('aria-label');
  if (label) return label;
  if (element.id) {
    const owner = document.querySelector(`label[for="${element.id}"]`);
    if (owner) return owner.textContent;
  }
  return element.textContent ?? '';
}

/** The text of every element aria-describedby names, joined by a space. */
export function description(element) {
  return (element.getAttribute('aria-describedby') ?? '')
    .split(' ')
    .filter(Boolean)
    .map((id) => document.getElementById(id)?.textContent ?? '')
    .join(' ');
}

export const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export { act };
