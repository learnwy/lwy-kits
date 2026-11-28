import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useState } from 'react';
import { accessibleName, load, mount, type } from '#tests/support/dom.mjs';

// The kit's composite inputs: a number that is always a number (with a unit and an optional
// slider) and a colour (native picker plus a validated hex field), both wired by a Field.
const { Field } = await load('/src/components/field/field.tsx');
const { NumberField } = await load('/src/components/number-field/number-field.tsx');
const { ColorInput } = await load('/src/components/color-input/color-input.tsx');

/** A controlled control and an `<output>` showing what reached the page. */
function Harness({ control, initial, ...props }) {
  const [value, setValue] = useState(initial);
  return h(
    'div',
    null,
    h(control, { ...props, value, onChange: setValue }),
    h('output', null, String(value)),
  );
}

test('the Field label keeps the case it was given, so a symbol stays a symbol', async () => {
  const view = await mount(
    h(Field, { label: 'Arrival rate λ' }, h(NumberField, { value: 2, onChange() {} })),
  );
  const label = view.container.querySelector('label');
  assert.equal(label.textContent, 'Arrival rate λ');
  assert.doesNotMatch(label.className, /\buppercase\b/);
  await view.unmount();
});

test('NumberField reports numbers only, keeps an emptied draft, and shows its unit', async () => {
  const view = await mount(
    h(
      Field,
      { label: 'Blur' },
      h(Harness, { control: NumberField, initial: 4, unit: 'px', min: 0 }),
    ),
  );
  const input = view.container.querySelector('input[type="number"]');
  assert.equal(accessibleName(input), 'Blur');
  assert.equal(input.min, '0');
  assert.match(view.container.textContent, /px/);
  await type(input, '12');
  assert.equal(view.container.querySelector('output').textContent, '12');
  await type(input, '');
  assert.equal(input.value, '');
  assert.equal(view.container.querySelector('output').textContent, '12');
  await view.unmount();
});

test('a NumberField slider moves the number, and the label names both controls', async () => {
  const view = await mount(
    h(
      Field,
      { label: 'Angle' },
      h(Harness, { control: NumberField, initial: 90, min: 0, max: 360, slider: true }),
    ),
  );
  const slider = view.container.querySelector('input[type="range"]');
  const input = view.container.querySelector('input[type="number"]');
  assert.equal(accessibleName(slider), 'Angle');
  assert.equal(accessibleName(input), 'Angle');
  await type(slider, '180');
  assert.equal(view.container.querySelector('output').textContent, '180');
  assert.equal(input.value, '180');
  await view.unmount();
});

test('NumberField outside a Field is named by its label', async () => {
  const view = await mount(h(NumberField, { value: 1, onChange() {}, label: 'Opacity (%)' }));
  assert.equal(accessibleName(view.container.querySelector('input')), 'Opacity (%)');
  await view.unmount();
});

test('ColorInput keeps a half-typed hex marked invalid and reports a valid one', async () => {
  const view = await mount(
    h(Harness, { control: ColorInput, initial: '#336699', label: 'Stop 1 colour' }),
  );
  const [picker, hex] = view.container.querySelectorAll('input');
  assert.equal(picker.type, 'color');
  assert.equal(accessibleName(picker), 'Stop 1 colour picker');
  assert.equal(accessibleName(hex), 'Stop 1 colour hex value');
  await type(hex, '#f8');
  assert.equal(hex.getAttribute('aria-invalid'), 'true');
  assert.equal(view.container.querySelector('output').textContent, '#336699');
  await type(hex, '#F80');
  assert.equal(hex.getAttribute('aria-invalid'), null);
  assert.equal(view.container.querySelector('output').textContent, '#ff8800');
  assert.equal(hex.value, '#F80');
  await type(picker, '#00ff00');
  assert.equal(hex.value, '#00ff00');
  await view.unmount();
});

test('ColorInput inside a Field is named by the field label, its picker distinctly', async () => {
  const view = await mount(
    h(Field, { label: 'Background' }, h(ColorInput, { value: '#ffffff', onChange() {} })),
  );
  const [picker, hex] = view.container.querySelectorAll('input');
  assert.equal(accessibleName(picker), 'Background picker');
  assert.equal(accessibleName(hex), 'Background');
  await view.unmount();
});
