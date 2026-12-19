import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { act, createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { renderToStaticMarkup } from 'react-dom/server';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// The accessibility baseline of the components the web app and its hosted services use most: each has an
// accessible name, and each interactive one has a keyboard path. Behavior runs in a jsdom
// window; the dialog-based Drawer is checked on its rendered markup (jsdom has no showModal).
const dom = new JSDOM('<!doctype html><body></body>', { pretendToBeVisual: true });
for (const name of ['window', 'document', 'navigator', 'HTMLElement', 'Node', 'KeyboardEvent']) {
  Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { Select, Switch } = await loader.load('/src/components/form/form.tsx');
const { DatePicker } = await loader.load('/src/components/date-picker/date-picker.tsx');
const { Table } = await loader.load('/src/components/table/table.tsx');
const { Drawer } = await loader.load('/src/components/drawer/drawer.tsx');
const { ItemCard } = await loader.load('/src/components/card/card.tsx');

async function mount(element) {
  const container = document.createElement('div');
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(element));
  return {
    container,
    unmount: async () => {
      await act(async () => root.unmount());
      container.remove();
    },
  };
}

async function press(target, key) {
  await act(async () => {
    target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
  });
}

/** The accessible name from aria-labelledby or aria-label, as assistive technology reads it. */
function accessibleName(element) {
  const ids = element.getAttribute('aria-labelledby');
  if (ids) {
    return ids
      .split(' ')
      .map((id) => document.getElementById(id)?.textContent ?? '')
      .join(' ');
  }
  return element.getAttribute('aria-label') ?? element.textContent ?? '';
}

test('Select is a native select named by its label', async () => {
  const view = await mount(
    createElement(Select, {
      ariaLabel: 'Building',
      value: 'a',
      onChange: () => {},
      options: [{ value: 'a', label: 'A' }],
    }),
  );
  const select = view.container.querySelector('select');
  assert.equal(accessibleName(select), 'Building');
  await view.unmount();
});

test('Switch is one native button named by its label; a click on the label toggles it', async () => {
  const changes = [];
  const view = await mount(
    createElement(Switch, { checked: false, onChange: (v) => changes.push(v), label: 'Favorites' }),
  );
  const control = view.container.querySelector('[role="switch"]');
  // A native button is focusable and activated by Enter and Space by the browser itself.
  assert.equal(control.tagName, 'BUTTON');
  assert.equal(control.getAttribute('type'), 'button');
  assert.equal(accessibleName(control), 'Favorites');
  assert.equal(control.getAttribute('aria-checked'), 'false');
  const labelText = [...control.querySelectorAll('span')].find(
    (s) => s.textContent === 'Favorites',
  );
  await act(async () => labelText.click());
  assert.deepEqual(changes, [true]);
  await view.unmount();

  // A rich label names the switch too.
  const rich = await mount(
    createElement(Switch, {
      checked: true,
      onChange: () => {},
      label: createElement('strong', null, 'Only favorites'),
    }),
  );
  assert.equal(accessibleName(rich.container.querySelector('[role="switch"]')), 'Only favorites');
  await rich.unmount();
});

test('DatePicker announces its popup, opens a named dialog, and Escape returns focus', async () => {
  const view = await mount(
    createElement(DatePicker, { ariaLabel: 'Date', value: '2026-10-12', onChange: () => {} }),
  );
  const button = view.container.querySelector('button');
  assert.equal(accessibleName(button), 'Date');
  assert.equal(button.getAttribute('aria-haspopup'), 'dialog');
  assert.equal(button.getAttribute('aria-expanded'), 'false');

  await act(async () => button.click());
  const dialog = view.container.querySelector('[role="dialog"]');
  assert.ok(dialog, 'the calendar opens as a dialog');
  assert.equal(accessibleName(dialog), 'Date');
  assert.equal(button.getAttribute('aria-expanded'), 'true');
  assert.ok(dialog.contains(document.activeElement), 'focus moves into the calendar');

  await press(document.activeElement, 'Escape');
  assert.equal(view.container.querySelector('[role="dialog"]'), null);
  assert.equal(button.getAttribute('aria-expanded'), 'false');
  assert.equal(document.activeElement, button);

  // Tabbing out of the open calendar closes it.
  const outside = document.createElement('button');
  document.body.append(outside);
  await act(async () => button.click());
  assert.ok(view.container.querySelector('[role="dialog"]'));
  await act(async () => outside.focus());
  assert.equal(view.container.querySelector('[role="dialog"]'), null);
  assert.equal(button.getAttribute('aria-expanded'), 'false');
  outside.remove();
  await view.unmount();
});

test('Table names its columns and, when given, itself', async () => {
  const view = await mount(
    createElement(Table, {
      label: 'Recent events',
      columns: [
        { key: 'name', label: 'Name' },
        { key: 'count', label: 'Count' },
      ],
      rows: [{ name: 'a', count: 1 }],
    }),
  );
  const table = view.container.querySelector('table');
  assert.equal(accessibleName(table), 'Recent events');
  const headers = [...table.querySelectorAll('th')];
  assert.deepEqual(
    headers.map((th) => [th.textContent, th.getAttribute('scope')]),
    [
      ['Name', 'col'],
      ['Count', 'col'],
    ],
  );
  await view.unmount();
});

test('Drawer is a dialog named by its title with a named close button', () => {
  const markup = renderToStaticMarkup(
    createElement(Drawer, { open: false, onClose: () => {}, title: 'Skill file' }, 'body'),
  );
  const fragment = JSDOM.fragment(markup);
  const dialog = fragment.querySelector('dialog');
  const titleId = dialog.getAttribute('aria-labelledby');
  assert.ok(titleId);
  assert.equal(fragment.getElementById(titleId).textContent, 'Skill file');
  const close = fragment.querySelector('button');
  assert.ok(close.getAttribute('aria-label').length > 0);
});

test('a start-side Drawer is a side sheet an opener can target, with its own close name', () => {
  const markup = renderToStaticMarkup(
    createElement(
      Drawer,
      {
        open: false,
        onClose: () => {},
        title: 'Navigation',
        side: 'start',
        id: 'nav-sheet',
        className: 'shell-sheet',
        closeLabel: 'Close navigation',
      },
      'body',
    ),
  );
  const fragment = JSDOM.fragment(markup);
  // `aria-controls="nav-sheet"` on the opener resolves to this dialog.
  const dialog = fragment.getElementById('nav-sheet');
  assert.equal(dialog.tagName, 'DIALOG');
  assert.equal(dialog.dataset.side, 'start');
  assert.ok(
    dialog.classList.contains('shell-sheet') && dialog.classList.contains('lwy-detail-dialog'),
  );
  assert.equal(fragment.querySelector('button').getAttribute('aria-label'), 'Close navigation');
  // The default stays the right-hand detail panel.
  const detail = JSDOM.fragment(
    renderToStaticMarkup(createElement(Drawer, { open: false, onClose: () => {} }, 'body')),
  ).querySelector('dialog');
  assert.equal(detail.dataset.side, 'end');
  assert.equal(detail.id, '');
});

test('a clickable ItemCard is a native button named by its content', async () => {
  let clicks = 0;
  const view = await mount(
    createElement(ItemCard, { name: 'demo', description: 'a rule', onClick: () => clicks++ }),
  );
  const card = view.container.firstElementChild;
  // A native button is focusable and activated by Enter and Space by the browser itself.
  assert.equal(card.tagName, 'BUTTON');
  assert.equal(card.getAttribute('type'), 'button');
  assert.match(accessibleName(card), /demo/);
  assert.equal(card.querySelector('div'), null, 'only phrasing content inside the button');
  await act(async () => card.click());
  assert.equal(clicks, 1);
  await view.unmount();

  const plain = await mount(createElement(ItemCard, { name: 'demo' }));
  const still = plain.container.firstElementChild;
  assert.equal(still.tagName, 'DIV');
  assert.equal(still.getAttribute('role'), null);
  assert.equal(still.getAttribute('tabindex'), null);
  await plain.unmount();
});
