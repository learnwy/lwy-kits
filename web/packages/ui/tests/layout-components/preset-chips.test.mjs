import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h } from 'react';
import { accessibleName, click, load, mount } from '#tests/support/dom.mjs';

// A row of preset buttons (`PresetChips`), as the pages wrote it by hand: an `aria-label`led
// fieldset of small buttons that say whether they are pressed (big-o's speeds, the SLO windows),
// plain action rows (the aspect-ratio presets), several-on toggles (big-o's classes), and the
// segmented mode strips (the algorithm lab's mode, the reports period).
const { PresetChips } = await load('/src/components/preset-chips/index.ts');
const { FieldGroup } = await load('/src/components/field-group/index.ts');

const WINDOWS = [
  { id: 7, label: '7 days' },
  { id: 28, label: '28 days' },
  { id: 30, label: '30 days' },
];
const buttons = (view) => [...view.container.querySelectorAll('button')];
const pressed = (view) => buttons(view).map((button) => button.getAttribute('aria-pressed'));

test('a preset row is a group named by a hidden legend, and pressing a preset hands back its id', async () => {
  const chosen = [];
  const view = await mount(
    h(PresetChips, {
      label: 'Common windows',
      items: WINDOWS,
      value: 28,
      onChange: (id) => chosen.push(id),
      part: 'windows',
    }),
  );
  const group = view.container.querySelector('fieldset');
  assert.equal(group.dataset.part, 'windows');
  const legend = group.querySelector(':scope > legend');
  assert.equal(legend.textContent, 'Common windows');
  assert.equal(legend.className, 'sr-only');
  assert.deepEqual(pressed(view), ['false', 'true', 'false']);
  assert.deepEqual(
    buttons(view).map((button) => [button.dataset.preset, accessibleName(button), button.type]),
    [
      ['7', '7 days', 'button'],
      ['28', '28 days', 'button'],
      ['30', '30 days', 'button'],
    ],
  );
  await click(buttons(view)[2]);
  assert.deepEqual(chosen, [30]);
  await view.unmount();
});

test('without a value the presets are plain actions; with several values each says whether it is on', async () => {
  const actions = await mount(
    h(PresetChips, {
      label: 'Presets',
      labelDisplay: 'visible',
      items: WINDOWS,
      onChange: () => {},
    }),
  );
  assert.deepEqual(pressed(actions), [null, null, null]);
  assert.notEqual(
    actions.container.querySelector('legend').className,
    'sr-only',
    'a visible label is a visible legend',
  );
  await actions.unmount();

  const toggles = await mount(
    h(PresetChips, { label: 'Classes drawn', items: WINDOWS, value: [7, 30], onChange: () => {} }),
  );
  assert.deepEqual(pressed(toggles), ['true', 'false', 'true']);
  await toggles.unmount();
});

test('a segmented strip fills the chosen mode and leaves the others quiet', async () => {
  const view = await mount(
    h(PresetChips, {
      label: 'Mode',
      appearance: 'segmented',
      items: [
        { id: 'practice', label: 'Practice', title: 'Predict each step yourself.' },
        { id: 'watch', label: 'Watch' },
      ],
      value: 'watch',
      onChange: () => {},
    }),
  );
  const [practice, watch] = buttons(view);
  assert.equal(practice.title, 'Predict each step yourself.');
  assert.deepEqual(pressed(view), ['false', 'true']);
  assert.match(watch.className, /\bbg-accent\b/);
  assert.doesNotMatch(practice.className, /\bbg-accent\b/);
  assert.match(view.container.querySelector('fieldset').className, /\bbg-panel-2\b/);
  await view.unmount();
});

test('a disabled FieldGroup disables every control inside it', async () => {
  const view = await mount(
    h(
      FieldGroup,
      { legend: 'Safe repairs', disabled: true },
      h(PresetChips, { label: 'Fixes', items: WINDOWS, onChange: () => {} }),
    ),
  );
  const outer = view.container.querySelector('fieldset');
  assert.equal(outer.disabled, true);
  assert.ok(buttons(view).every((button) => button.matches(':disabled')));
  await view.unmount();
});
