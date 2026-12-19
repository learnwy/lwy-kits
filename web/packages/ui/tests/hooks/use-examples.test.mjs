import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useState } from 'react';
import { act, load, mount } from '#tests/support/dom.mjs';

// The example picker's plumbing (`useExamples`): the cases every tool page's browser test drove
// through its own copy (age-calc, pace-calc, commit-message, …) — loading an example applies it
// and marks it loaded, an edit of the reader's own clears the mark, and an unknown id changes
// nothing.
const { useExamples } = await load('/src/components/tool-frame/index.ts');

const EXAMPLES = [
  { id: 'marathon', label: 'Marathon', distance: '42.195' },
  { id: 'five-k', label: '5 km', distance: '5' },
];

let page;
function Page({ initial }) {
  const [distance, setDistance] = useState('');
  const choice = useExamples(EXAMPLES, {
    apply: (example) => setDistance(example.distance),
    label: (example) => `«${example.label}»`,
    pickerLabel: 'Races',
    initial,
  });
  page = { distance, setDistance, ...choice };
  return null;
}

test('loading an example applies it and marks it loaded; labels come from the page', async () => {
  const view = await mount(h(Page));
  assert.deepEqual(page.examples.items, [
    { id: 'marathon', label: '«Marathon»' },
    { id: 'five-k', label: '«5 km»' },
  ]);
  assert.equal(page.examples.label, 'Races');
  assert.equal(page.examples.value, undefined, 'the inputs start as the reader’s own');
  await act(async () => page.examples.onChange('five-k'));
  assert.equal(page.distance, '5');
  assert.equal(page.examples.value, 'five-k');
  await view.unmount();
});

test('an edit through `editing` or `edited` makes the inputs the reader’s own again', async () => {
  const view = await mount(h(Page));
  await act(async () => page.examples.onChange('marathon'));
  await act(async () => page.editing(page.setDistance)('21.1'));
  assert.equal(page.distance, '21.1', 'the wrapped setter still sets');
  assert.equal(page.examples.value, undefined);

  await act(async () => page.examples.onChange('marathon'));
  assert.equal(page.examples.value, 'marathon');
  await act(async () => page.edited());
  assert.equal(page.examples.value, undefined);
  assert.equal(page.distance, '42.195', '`edited` changes no input');
  await view.unmount();
});

test('an unknown id changes nothing; `initial` names the example the inputs start with', async () => {
  const view = await mount(h(Page, { initial: 'marathon' }));
  assert.equal(page.examples.value, 'marathon');
  await act(async () => page.examples.onChange('missing'));
  assert.equal(page.examples.value, 'marathon');
  assert.equal(page.distance, '');
  await view.unmount();
});
