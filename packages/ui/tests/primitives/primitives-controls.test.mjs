import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useState } from 'react';
import { accessibleName, click, description, load, mount, type } from '#tests/support/dom.mjs';

// The kit's control primitives: each is a native element with an accessible name, and a Field
// wires its label, hint, and error into the control it holds.
const { Button } = await load('/src/components/button/button.tsx');
const { Field } = await load('/src/components/field/field.tsx');
const { TextInput } = await load('/src/components/text-input/text-input.tsx');
const { TextArea } = await load('/src/components/text-area/text-area.tsx');
const { NumberInput, parseNumber } = await load('/src/components/number-input/number-input.tsx');
const { Select } = await load('/src/components/form/form.tsx');
const { Table } = await load('/src/components/table/table.tsx');
const { BarChart, barHeights } = await load('/src/components/chart/chart.tsx');
const { Sidebar } = await load('/src/components/sidebar/sidebar.tsx');
const { StatCard, SectionCard, ItemCard } = await load('/src/components/card/card.tsx');
const { Icons } = await load('/src/components/icon/icons.ts');

test('Button is a native button that does not submit by default', async () => {
  let clicks = 0;
  const view = await mount(h(Button, { onClick: () => clicks++ }, 'Save'));
  const button = view.container.querySelector('button');
  assert.equal(button.getAttribute('type'), 'button');
  assert.equal(accessibleName(button), 'Save');
  await click(button);
  assert.equal(clicks, 1);
  await view.unmount();
});

test('a loading Button keeps its name, is busy, and ignores clicks', async () => {
  let clicks = 0;
  const view = await mount(h(Button, { loading: true, onClick: () => clicks++ }, 'Save'));
  const button = view.container.querySelector('button');
  assert.equal(button.getAttribute('aria-busy'), 'true');
  assert.equal(button.disabled, true);
  assert.equal(accessibleName(button), 'Save');
  await click(button);
  assert.equal(clicks, 0);
  await view.unmount();
});

test('an icon-only Button is named by its label', async () => {
  const view = await mount(h(Button, { icon: Icons.Copy, label: 'Copy path', variant: 'ghost' }));
  const button = view.container.querySelector('button');
  assert.equal(accessibleName(button), 'Copy path');
  assert.equal(button.getAttribute('title'), 'Copy path');
  assert.equal(button.querySelector('svg').getAttribute('aria-hidden'), 'true');
  await view.unmount();
});

test('Field names its control, describes it by the hint, and marks an error', async () => {
  function Form({ error }) {
    const [name, setName] = useState('');
    return h(
      'div',
      null,
      h(
        Field,
        { label: 'Name', hint: 'Lowercase letters', error, required: true },
        h(TextInput, { value: name, onChange: setName, mono: true }),
      ),
      h('output', null, name),
    );
  }
  const view = await mount(h(Form, { error: undefined }));
  const input = view.container.querySelector('input');
  assert.equal(accessibleName(input), 'Name*');
  assert.equal(description(input), 'Lowercase letters');
  assert.equal(input.getAttribute('aria-invalid'), null);
  assert.equal(input.required, true);

  await type(input, 'demo');
  assert.equal(view.container.querySelector('output').textContent, 'demo');

  await view.rerender(h(Form, { error: 'Already taken' }));
  assert.equal(input.getAttribute('aria-invalid'), 'true');
  assert.equal(description(input), 'Lowercase letters Already taken');
  await view.unmount();
});

test('TextArea and Select take their wiring from a Field too', async () => {
  const view = await mount(
    h(
      'div',
      null,
      h(Field, { label: 'Notes', error: 'Too long' }, h(TextArea, { value: '', onChange() {} })),
      h(
        Field,
        { label: 'Building' },
        h(Select, { value: 'a', onChange() {}, options: [{ value: 'a', label: 'A' }] }),
      ),
    ),
  );
  const area = view.container.querySelector('textarea');
  assert.equal(accessibleName(area), 'Notes');
  assert.equal(area.getAttribute('aria-invalid'), 'true');
  assert.equal(description(area), 'Too long');
  assert.equal(accessibleName(view.container.querySelector('select')), 'Building');
  await view.unmount();
});

test('a control outside a Field is named by aria-label and marked by invalid', async () => {
  const view = await mount(
    h(TextInput, { value: '', onChange() {}, 'aria-label': 'Search', invalid: true }),
  );
  const input = view.container.querySelector('input');
  assert.equal(accessibleName(input), 'Search');
  assert.equal(input.getAttribute('aria-invalid'), 'true');
  await view.unmount();
});

test('NumberInput reports numbers, null for empty text, and follows outside changes', async () => {
  assert.equal(parseNumber(''), null);
  assert.equal(parseNumber('  '), null);
  assert.equal(parseNumber('abc'), null);
  assert.equal(parseNumber('-1.5'), -1.5);

  const changes = [];
  const view = await mount(
    h(NumberInput, { value: 3, onChange: (v) => changes.push(v), 'aria-label': 'Limit' }),
  );
  const input = view.container.querySelector('input');
  assert.equal(input.type, 'number');
  assert.equal(input.value, '3');
  await type(input, '12');
  await type(input, '');
  assert.deepEqual(changes, [12, null]);
  await view.rerender(h(NumberInput, { value: 7, onChange() {}, 'aria-label': 'Limit' }));
  assert.equal(input.value, '7');
  await view.unmount();
});

test('Table numbers rows as row headers and marks and titles cells', async () => {
  const rows = [{ a: 'x' }, { a: undefined }];
  const view = await mount(
    h(Table, {
      label: 'Preview',
      rowNumbers: true,
      maxHeight: '420px',
      compact: true,
      rows,
      columns: [
        {
          key: 'a',
          label: 'A',
          cellTone: (row) => (row.a === undefined ? 'warn' : undefined),
          cellTitle: (row) => (row.a === undefined ? 'missing' : undefined),
        },
      ],
    }),
  );
  const table = view.container.querySelector('table');
  const corner = table.querySelector('thead th');
  assert.ok(corner.classList.contains('text-fs-2'));
  assert.ok(table.tBodies[0].classList.contains('tabular-nums'));
  assert.equal(corner.textContent, '#');
  assert.equal(accessibleName(corner), 'Row number');
  const rowHeaders = [...table.querySelectorAll('tbody th')];
  assert.deepEqual(
    rowHeaders.map((th) => [th.textContent, th.getAttribute('scope')]),
    [
      ['1', 'row'],
      ['2', 'row'],
    ],
  );
  const cells = [...table.querySelectorAll('tbody td')];
  assert.equal(cells[0].getAttribute('title'), null);
  assert.equal(cells[1].getAttribute('title'), 'missing');
  assert.match(cells[1].className, /warn-soft/);
  await view.unmount();
});

test('BarChart scales to the largest value, keeps gaps, and names every bar', async () => {
  const bars = [
    { key: 1, value: 10, label: '10:00: 10' },
    { key: 2, label: '10:05: no samples' },
    { key: 3, value: 0, label: '10:10: 0' },
    { key: 4, value: 40, label: '10:15: 40' },
  ];
  assert.deepEqual(barHeights(bars), [25, 0, 2, 100]);
  assert.deepEqual(barHeights([{ key: 1, value: 0, label: '' }]), [0]);

  const view = await mount(
    h(BarChart, { title: 'Latency', bars, summary: '40', startLabel: '10:00' }),
  );
  const named = [...view.container.querySelectorAll('[role="img"]')].map(accessibleName);
  assert.deepEqual(
    named,
    bars.map((bar) => bar.label),
  );
  assert.match(view.container.querySelector('figcaption').textContent, /Latency.*40/);
  await view.unmount();
});

test('sidebar links guard ordinary navigation and leave modified clicks to the browser', async (t) => {
  const reader = { id: 'reader', menu: 'Reader', boundary: 'self', path: '/ext/reader' };
  const action = { id: 'action', menu: 'Action', boundary: 'base' };
  const selected = [];
  const view = await mount(
    h(Sidebar, {
      menu: { groups: [{ group: 'learn', label: 'Learn', items: [reader, action] }] },
      activeId: reader.id,
      itemHref: (group, item) => (item === reader ? `/${group}/${item.id}` : undefined),
      onSelect: (item) => selected.push(item),
    }),
  );
  t.after(view.unmount);
  const link = view.container.querySelector('a[aria-current="page"]');
  assert.equal(link?.getAttribute('href'), '/learn/reader');

  // Observe React's decision after bubbling, then suppress jsdom's attempted real navigation.
  function clickLink(init) {
    let prevented;
    document.addEventListener(
      'click',
      (event) => {
        prevented = event.defaultPrevented;
        event.preventDefault();
      },
      { once: true },
    );
    link.dispatchEvent(
      new window.MouseEvent('click', { bubbles: true, cancelable: true, ...init }),
    );
    return prevented;
  }

  assert.equal(clickLink({ button: 0 }), true);
  assert.equal(selected[0], reader);
  for (const init of [
    { metaKey: true },
    { ctrlKey: true },
    { shiftKey: true },
    { altKey: true },
    { button: 1 },
    { button: 2 },
  ]) {
    assert.equal(clickLink(init), false);
  }
  assert.deepEqual(selected, [reader]);
  const button = view.container.querySelector('.lwy-nav-section-items button');
  assert.equal(button.textContent, 'Action');
  await click(button);
  assert.equal(selected[1], action);
});
test('cards use the shared scale for display values, item labels and panel spacing', async (t) => {
  const view = await mount(
    h(
      SectionCard,
      { title: 'Overview' },
      h(StatCard, { label: 'Count', value: h('output', null, 123) }),
      h(ItemCard, { name: 'Report', onClick() {} }),
    ),
  );
  t.after(view.unmount);
  const value = view.container.querySelector('output');
  assert.ok(value.closest('.text-fs-display.tabular-nums'));
  assert.ok(value.closest('.p-4')?.parentElement.classList.contains('p-5'));
  const item = view.container.querySelector('button');
  assert.ok(item.classList.contains('p-4'));
  assert.equal(item.querySelector('.text-fs-3')?.textContent, 'Report');
});
