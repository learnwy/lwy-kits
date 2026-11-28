import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { accessibleName, act, load, mount } from '#tests/support/dom.mjs';

// A tool page's header: the example picker the page supplies sits beside the on-device note,
// both in the page actions (framed, the sticky header bar), and `FieldGroup` names a group of
// fields with its legend. The bar's stickiness and the workbench's pane scrolling are layout,
// checked in a consumer's browser test (lwy's unit-price bundle) with a real viewport.
const { ToolFrame } = await load('/src/components/tool-frame/index.ts');
const { PageFrame, ToolPageContext } = await load('/src/components/page-frame/index.ts');
const { FieldGroup } = await load('/src/components/field-group/index.ts');
const { Field } = await load('/src/components/field/index.ts');
const { TextInput } = await load('/src/components/text-input/index.ts');

const examples = [
  { id: 'golden', label: 'Golden ratio' },
  { id: 'major-third', label: 'Major third' },
];

/** Chooses an option of a select the way a person does, so React sees the change. */
async function choose(select, value) {
  const setter = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(select), 'value').set;
  await act(async () => {
    setter.call(select, value);
    select.dispatchEvent(new window.Event('change', { bubbles: true }));
  });
}

/** A framed page's query: the host's embedded presentation hint. */
const framed = { params: new URLSearchParams('embedded=1'), set: () => {} };

test('the example picker is a named select beside the note; choosing one hands the page its id', async () => {
  const chosen = [];
  const frame = (value) =>
    h(
      ToolPageContext.Provider,
      { value: { title: 'Type scale', description: '', active: true, search: framed } },
      h(
        ToolFrame,
        { examples: { items: examples, value, onChange: (id) => chosen.push(id) } },
        'body',
      ),
    );
  const view = await mount(frame(undefined));
  const bar = view.container.querySelector('[data-part="page-bar"]');
  const select = bar.querySelector('select');
  assert.equal(accessibleName(select), 'Examples');
  // Picker first, then the note: the note ends the row.
  assert.deepEqual(
    [...bar.children].map((child) => child.className),
    ['lwy-tool-examples', 'lwy-tool-local'],
  );
  // Nothing loaded yet: a prompt option first, then the examples in the page's order.
  assert.deepEqual(
    [...select.options].map((option) => option.textContent),
    ['Load an example', 'Golden ratio', 'Major third'],
  );
  await choose(select, 'major-third');
  assert.deepEqual(chosen, ['major-third']);
  // Choosing the prompt loads nothing.
  await choose(select, '');
  assert.deepEqual(chosen, ['major-third']);

  // A loaded example is the selection, and the prompt is gone.
  await view.rerender(frame('golden'));
  const loaded = view.container.querySelector('[data-part="page-bar"] select');
  assert.equal(loaded.value, 'golden');
  assert.deepEqual(
    [...loaded.options].map((option) => option.value),
    ['golden', 'major-third'],
  );
  await view.unmount();
});

test('a page names the picker in its own words, and passes no picker at all by default', async () => {
  const named = await mount(
    h(
      ToolFrame,
      {
        title: 'Type scale',
        examples: { items: examples, onChange: () => {}, label: 'Preset scales' },
      },
      'body',
    ),
  );
  assert.equal(accessibleName(named.container.querySelector('select')), 'Preset scales');
  await named.unmount();

  const plain = await mount(h(ToolFrame, { title: 'Type scale' }, 'body'));
  assert.equal(plain.container.querySelector('select'), null);
  assert.equal(plain.container.querySelector('[data-part="examples"]'), null);
  assert.ok(plain.container.querySelector('.lwy-tool-local'));
  await plain.unmount();
});

test('a PageFrame page offers the same picker first among its own actions', async () => {
  const chosen = [];
  const bills = [
    { id: 'flat', label: 'Flat rate' },
    { id: 'tiered', label: 'Tiered' },
  ];
  const page = (search) =>
    h(
      PageFrame,
      {
        title: 'Electricity bill',
        search,
        examples: { items: bills, onChange: (id) => chosen.push(id), label: 'Example bills' },
        actions: h('button', { type: 'button', 'data-action': 'save' }, 'Save'),
      },
      'body',
    );
  const view = await mount(page(framed));
  const bar = view.container.querySelector('[data-part="page-bar"]');
  assert.deepEqual(
    [...bar.children].map((child) => child.dataset.part ?? child.dataset.action),
    ['examples', 'save'],
  );
  const select = bar.querySelector('[data-part="examples"] select');
  assert.equal(accessibleName(select), 'Example bills');
  assert.equal(select.options[0].textContent, 'Load an example');
  await choose(select, 'tiered');
  assert.deepEqual(chosen, ['tiered']);
  // No on-device note: a PageFrame page may save what it holds.
  assert.equal(view.container.querySelector('.lwy-tool-local'), null);
  await view.unmount();

  // Unframed, the picker leads the actions beside the heading; with only examples, a bar too.
  const own = await mount(page({ params: new URLSearchParams(), set: () => {} }));
  assert.ok(own.container.querySelector('h1:not(.sr-only)'));
  assert.ok(own.container.querySelector('[data-part="examples"] select'));
  await own.unmount();
  const only = await mount(
    h(
      PageFrame,
      { title: 'Bill', search: framed, examples: { items: bills, onChange: () => {} } },
      'body',
    ),
  );
  const onlyBar = only.container.querySelector('[data-part="page-bar"]');
  assert.ok(onlyBar?.querySelector('[data-part="examples"]'), 'examples alone make the bar');
  await only.unmount();
});

test('a FieldGroup is a fieldset named by its legend, visible or for assistive technology only', async () => {
  const view = await mount(
    h(
      'div',
      null,
      h(
        FieldGroup,
        { legend: 'Smallest screen', appearance: 'boxed', part: 'end-min' },
        h(Field, { label: 'Base size' }, h(TextInput, { value: '18', onChange: () => {} })),
      ),
      h(FieldGroup, { legend: 'Presets', legendDisplay: 'hidden', layout: 'row' }, 'chips'),
    ),
  );
  const [boxed, hidden] = view.container.querySelectorAll('fieldset');
  assert.equal(boxed.dataset.part, 'end-min');
  assert.equal(boxed.querySelector(':scope > legend').textContent, 'Smallest screen');
  assert.equal(accessibleName(boxed.querySelector('input')), 'Base size');
  assert.equal(hidden.querySelector(':scope > legend').className, 'sr-only');
  assert.equal(hidden.querySelector(':scope > legend').textContent, 'Presets');
  await view.unmount();
});
