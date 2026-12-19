import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useState } from 'react';
import { act, load, mount, type } from '#tests/support/dom.mjs';

// DateField and DateTimeField when the page moves their bounds: a typed date refused under the
// old `max` is reported once the new one accepts it, without the reader touching the field. A
// bound moving back marks the date again but reports nothing, so the page keeps the date to
// compare against the bound.
const { DateField } = await load('/src/components/date-field/index.ts');
const { DateTimeField } = await load('/src/components/date-time-field/index.ts');
const { ClockProvider } = await load('/src/hooks/use-clock/index.ts');

const clock = { now: () => Date.UTC(2026, 9, 21, 4, 0, 0) };

/** A controlled control recording every `onChange`, with an `<output>` of the page's value. */
function Harness({ control, calls, ...props }) {
  const [value, setValue] = useState('');
  const onChange = (next) => {
    calls.push(next);
    setValue(next);
  };
  return h(
    ClockProvider,
    { value: clock },
    h(control, { ...props, value, onChange }),
    h('output', null, value),
  );
}

const reported = (view) => view.container.querySelector('output').textContent;

test('a refused date is reported once a moved max accepts it, and only marked when it moves back', async () => {
  // An age calculator: the birth date may be at most the as-of date, which the page moves.
  const calls = [];
  const page = (max) => h(Harness, { control: DateField, label: 'Birth date', max, calls });
  const view = await mount(page('2026-10-21'));
  const input = view.container.querySelector('input');
  await act(async () => input.focus());
  await type(input, '2026-12-01');
  assert.equal(reported(view), '', 'after the as-of date: refused');
  await view.rerender(page('2027-01-01'));
  assert.equal(reported(view), '2026-12-01', 'the as-of date moved later: now accepted');
  assert.equal(input.getAttribute('aria-invalid'), null);
  await view.rerender(page('2027-01-01'));
  await view.rerender(page('2026-11-01'));
  assert.equal(input.getAttribute('aria-invalid'), 'true', 'moved back before it: marked');
  assert.equal(reported(view), '2026-12-01', 'and the page keeps the date');
  await view.rerender(page('2027-01-01'));
  assert.deepEqual(calls, ['2026-12-01'], 'reported once, an accepting move only');
  await view.unmount();
});

test('a date and time refused by max is reported once a moved max accepts it', async () => {
  const calls = [];
  const page = (max) => h(Harness, { control: DateTimeField, label: 'Arrival', max, calls });
  const view = await mount(page('2026-10-21T08:00'));
  const [dateInput, timeInput] = view.container.querySelectorAll('input');
  await type(dateInput, '2026-10-21');
  await type(timeInput, '21:30');
  assert.equal(reported(view), '');
  await view.rerender(page('2026-10-22T00:00'));
  assert.equal(reported(view), '2026-10-21T21:30');
  assert.deepEqual(calls, ['2026-10-21T21:30']);
  await view.unmount();
});
