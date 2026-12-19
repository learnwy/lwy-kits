import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement as h, useLayoutEffect, useState } from 'react';
import { accessibleName, act, click, description, load, mount, type } from '#tests/support/dom.mjs';

// The kit's date controls in a jsdom window: DateField (typed date + calendar), DateTimeField
// (date + time of day), and DatePicker's bounds and month/year navigation. The clock is fixed so
// "today" and the calendar's opening month do not depend on when the test runs.
const { DateField } = await load('/src/components/date-field/index.ts');
const { DateTimeField } = await load('/src/components/date-time-field/index.ts');
const { DatePicker } = await load('/src/components/date-picker/index.ts');
const { Field } = await load('/src/components/field/index.ts');
const { ClockProvider } = await load('/src/hooks/use-clock/index.ts');
const { usePreferences } = await load('/src/hooks/use-preferences/index.ts');

const NOW = Date.UTC(2026, 9, 21, 4, 0, 0); // 2026-10-21, midday in Asia
const clock = { now: () => NOW };

/** Sets the language (and region) preference for the tree, restoring the defaults after. */
function Preferences({ language = 'en', region = 'auto', children }) {
  const { setPreference } = usePreferences();
  useLayoutEffect(() => {
    setPreference('language', language);
    setPreference('region', region);
    setPreference('timeZone', 'Asia/Shanghai');
  }, [language, region, setPreference]);
  return children;
}

/** A controlled control and an `<output>` showing what reached the page. */
function Harness({ control, initial = '', language, region, ...props }) {
  const [value, setValue] = useState(initial);
  return h(
    ClockProvider,
    { value: clock },
    h(
      Preferences,
      { language, region },
      h(control, { ...props, value, onChange: setValue }),
      h('output', null, value),
    ),
  );
}

const reported = (view) => view.container.querySelector('output').textContent;
const textbox = (view) => view.container.querySelector('input');

/** Types `value` with the caret at `caret`, the way an edit in the middle of the text does. */
async function typeAt(input, value, caret) {
  const setter = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set;
  await act(async () => {
    setter.call(input, value);
    input.setSelectionRange(caret, caret);
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
}

async function typeKeys(input, keys) {
  for (const key of keys) await type(input, input.value + key);
}

const focus = (element) => act(async () => element.focus());
const blur = (element) => act(async () => element.blur());

test('DateField formats digits as they are typed and reports the date once it is whole', async () => {
  const view = await mount(h(Harness, { control: DateField, label: 'Birth date' }));
  const input = textbox(view);
  assert.equal(accessibleName(input), 'Birth date');
  await focus(input);
  await typeKeys(input, '199001');
  assert.equal(input.value, '1990-01');
  assert.equal(reported(view), '', 'an unfinished date reports nothing');
  assert.notEqual(input.getAttribute('aria-invalid'), 'true', 'no error while typing');
  await typeKeys(input, '20');
  assert.equal(input.value, '1990-01-20');
  assert.equal(reported(view), '1990-01-20');
  await view.unmount();
});

test('DateField keeps the caret after the same digit when an edit regroups the text', async () => {
  const view = await mount(
    h(Harness, { control: DateField, label: 'Date', initial: '1990-01-20' }),
  );
  const input = textbox(view);
  await focus(input);
  // Delete the 9 of the year: the digits regroup and the caret stays after the 1.
  await typeAt(input, '190-01-20', 1);
  assert.equal(input.value, '1900-12-0');
  assert.equal(input.selectionStart, 1);
  await typeAt(input, '18900-12-0', 2);
  assert.equal(input.value, '1890-01-20');
  assert.equal(input.selectionStart, 2);
  assert.equal(reported(view), '1890-01-20');
  await view.unmount();
});

test('DateField reads other ways of writing a date, says how, and rewrites it on blur', async () => {
  const view = await mount(h(Harness, { control: DateField, label: 'Date' }));
  const input = textbox(view);
  await focus(input);
  await type(input, '1990/1/20');
  assert.equal(reported(view), '1990-01-20');
  assert.match(description(input), /Read as January 20, 1990\./);
  await blur(input);
  assert.equal(input.value, '1990-01-20');
  assert.doesNotMatch(description(input), /Read as/);

  // Both numbers could be the month: the region's order (US, month first) is used and named,
  // and the text stays as typed so the reader can see what was assumed.
  await focus(input);
  await type(input, '03/04/1990');
  await blur(input);
  assert.equal(reported(view), '1990-03-04');
  assert.equal(input.value, '03/04/1990');
  assert.match(description(input), /taking the month first/);
  await view.unmount();
});

test('DateField explains an impossible or unfinished date and marks the input invalid', async () => {
  const view = await mount(h(Harness, { control: DateField, label: 'Date', required: true }));
  const input = textbox(view);
  assert.equal(input.required, true);
  await focus(input);
  await type(input, '1990-02-30');
  assert.equal(input.getAttribute('aria-invalid'), 'true');
  assert.match(description(input), /February 1990 has 28 days, so there is no day 30\./);
  assert.equal(reported(view), '');
  await type(input, '1990-0');
  assert.notEqual(input.getAttribute('aria-invalid'), 'true');
  await blur(input);
  assert.match(description(input), /This date is not finished/);
  await focus(input);
  await type(input, '');
  await blur(input);
  assert.match(description(input), /Enter a date\./);
  await view.unmount();
});

test('DateField refuses a typed date outside min and max', async () => {
  const view = await mount(
    h(Harness, { control: DateField, label: 'Date', min: '1900-01-01', max: '2026-10-21' }),
  );
  const input = textbox(view);
  await focus(input);
  await type(input, '20261022');
  assert.equal(input.value, '2026-10-22');
  assert.equal(input.getAttribute('aria-invalid'), 'true');
  assert.match(description(input), /Use a date on or before October 21, 2026\./);
  assert.equal(reported(view), '');
  await type(input, '1899/12/31');
  assert.match(description(input), /Use a date on or after January 1, 1900\./);
  await type(input, '2026-10-21');
  assert.equal(reported(view), '2026-10-21');
  await view.unmount();
});

test('DateField calendar: named by the label, bounded, no neighbouring-month buttons, picks', async () => {
  const view = await mount(
    h(Harness, { control: DateField, label: 'Arrival', min: '2026-10-05', max: '2026-11-20' }),
  );
  const button = view.container.querySelector('button[aria-haspopup="dialog"]');
  assert.equal(accessibleName(button), 'Calendar Arrival');
  await click(button);
  const dialog = view.container.querySelector('[role="dialog"]');
  assert.equal(accessibleName(dialog), 'Calendar Arrival');
  // It opens on today's month, inside the bounds; days before min cannot be picked.
  const dayButton = (day) => dialog.querySelector(`[data-day="${day}"] button`);
  assert.ok(dayButton('2026-10-21'), 'October is shown');
  assert.equal(dayButton('2026-10-04').disabled, true);
  assert.equal(dayButton('2026-10-05').disabled, false);
  // September's and November's days in October's grid have no button.
  assert.equal(dialog.querySelector('[data-outside] button'), null);
  // The month and year dropdowns are named and offer only months in the bounds.
  const [months, years] = dialog.querySelectorAll('select');
  assert.equal(months.getAttribute('aria-label'), 'Month');
  assert.equal(years.getAttribute('aria-label'), 'Year');
  assert.deepEqual(
    [...years.options].map((option) => option.value),
    ['2026'],
  );
  await click(dayButton('2026-10-12'));
  assert.equal(view.container.querySelector('[role="dialog"]'), null);
  assert.equal(textbox(view).value, '2026-10-12');
  assert.equal(reported(view), '2026-10-12');
  await view.unmount();
});

test('DateField inside a Field is its control: one id, the Field label, its own messages', async () => {
  function Page() {
    const [value, setValue] = useState('2026-10-21');
    return h(
      ClockProvider,
      { value: clock },
      h(
        Preferences,
        null,
        h(
          Field,
          { label: 'Start', hint: 'The first day of the plan.' },
          h(DateField, { value, onChange: setValue }),
        ),
        h('output', null, value),
      ),
    );
  }
  const view = await mount(h(Page));
  const input = textbox(view);
  const label = view.container.querySelector('label');
  assert.equal(label.htmlFor, input.id);
  assert.equal(accessibleName(input), 'Start');
  assert.match(description(input), /The first day of the plan\./);
  const button = view.container.querySelector('button[aria-haspopup="dialog"]');
  assert.equal(accessibleName(button), 'Calendar Start');
  await focus(input);
  await type(input, '2026-13');
  assert.equal(input.getAttribute('aria-invalid'), 'true');
  assert.match(description(input), /There is no month 13/);
  assert.equal(view.container.querySelector('output').textContent, '', 'the page hears no date');
  await view.unmount();
});

test('DateField follows a new value from the page but keeps an unfinished draft', async () => {
  function Page() {
    const [value, setValue] = useState('2026-10-21');
    return h(
      ClockProvider,
      { value: clock },
      h(
        Preferences,
        null,
        // A page that ignores the empty report keeps its old value while the text is unfinished.
        h(DateField, { ariaLabel: 'Day', value, onChange: (next) => next && setValue(next) }),
        h('button', { type: 'button', onClick: () => setValue('2027-01-01') }, 'Next year'),
      ),
    );
  }
  const view = await mount(h(Page));
  const input = textbox(view);
  assert.equal(accessibleName(input), 'Day');
  assert.equal(
    accessibleName(view.container.querySelector('button[aria-haspopup="dialog"]')),
    'Calendar for Day',
  );
  await focus(input);
  await type(input, '2026-1');
  assert.equal(input.value, '2026-1', 'the draft is not snapped back to the old value');
  await click(
    [...view.container.querySelectorAll('button')].find((b) => b.textContent === 'Next year'),
  );
  assert.equal(input.value, '2027-01-01');
  await view.unmount();
});

test('DateField speaks the page language: a Chinese date read and explained in Chinese', async () => {
  const cjk = (...points) => String.fromCodePoint(...points);
  const view = await mount(h(Harness, { control: DateField, label: 'Date', language: 'zh-CN' }));
  const input = textbox(view);
  await focus(input);
  await type(input, `1990${cjk(0x5e74)}1${cjk(0x6708)}20${cjk(0x65e5)}`);
  assert.equal(reported(view), '1990-01-20');
  // "Read as" in Chinese, with the date in Chinese.
  assert.ok(description(input).startsWith(cjk(0x8bc6, 0x522b, 0x4e3a)), description(input));
  assert.equal(
    accessibleName(view.container.querySelector('button[aria-haspopup="dialog"]')),
    `${cjk(0x65e5, 0x5386)} Date`,
  );
  await view.unmount();
});

test('the date row shrinks with its column: the input flexes and the button keeps its size', async () => {
  const view = await mount(h(Harness, { control: DateField, label: 'Date' }));
  const row = textbox(view).parentElement;
  assert.match(row.className, /\bflex\b/);
  assert.match(row.className, /\bmin-w-0\b/);
  assert.match(textbox(view).className, /\bw-full\b/);
  assert.match(textbox(view).className, /\bmin-w-0\b/);
  assert.match(row.querySelector('button').className, /\bshrink-0\b/);
  await view.unmount();
});

test('DateTimeField reports YYYY-MM-DDTHH:mm once both parts read, and checks min', async () => {
  const view = await mount(
    h(Harness, { control: DateTimeField, label: 'Departure', min: '2026-10-21T08:00' }),
  );
  const [dateInput, timeInput] = view.container.querySelectorAll('input');
  assert.equal(accessibleName(dateInput), 'Departure');
  assert.equal(accessibleName(timeInput), 'Departure Time');
  await focus(dateInput);
  await typeKeys(dateInput, '20261021');
  assert.equal(reported(view), '', 'no time yet');
  await focus(timeInput);
  await typeKeys(timeInput, '213');
  assert.equal(timeInput.value, '21:3');
  assert.equal(reported(view), '');
  await typeKeys(timeInput, '0');
  assert.equal(reported(view), '2026-10-21T21:30');
  await type(timeInput, '0730');
  assert.equal(timeInput.value, '07:30');
  assert.equal(reported(view), '');
  assert.match(description(timeInput), /Use a time on or after October 21, 2026/);
  await type(timeInput, '9:30 pm');
  assert.equal(reported(view), '2026-10-21T21:30');
  await blur(timeInput);
  assert.equal(timeInput.value, '21:30');
  await view.unmount();
});

test('DateTimeField asks for the missing part once the reader leaves it', async () => {
  const view = await mount(h(Harness, { control: DateTimeField, label: 'Arrival' }));
  const [dateInput, timeInput] = view.container.querySelectorAll('input');
  await focus(dateInput);
  await type(dateInput, '2026-10-21');
  await blur(dateInput);
  assert.match(description(timeInput), /Add the time\./);
  await focus(timeInput);
  await type(timeInput, '25');
  assert.match(description(timeInput), /There is no hour 25/);
  await view.unmount();
});

test('DatePicker keeps its API and adds bounds, disabled days, and month/year dropdowns', async () => {
  const view = await mount(
    h(Harness, {
      control: DatePicker,
      ariaLabel: 'Renews',
      min: '2027-03-10',
      max: '2028-06-30',
      disabledDays: (day) => day === '2027-03-15',
    }),
  );
  const button = view.container.querySelector('button');
  assert.equal(button.textContent.includes('Choose a date'), true);
  await click(button);
  const dialog = view.container.querySelector('[role="dialog"]');
  assert.equal(accessibleName(dialog), 'Renews');
  // Today (October 2026) is before min, so it opens on min's month.
  const day = (d) => dialog.querySelector(`[data-day="${d}"] button`);
  assert.ok(day('2027-03-10'), 'March 2027 is shown');
  assert.equal(day('2027-03-09').disabled, true);
  assert.equal(day('2027-03-15').disabled, true);
  const years = dialog.querySelectorAll('select')[1];
  assert.deepEqual(
    [...years.options].map((option) => option.value),
    ['2027', '2028'],
  );
  // Day buttons keep the widget's full-date names, which page browser tests click by.
  assert.equal(day('2027-03-11').getAttribute('aria-label'), 'Thursday, March 11th, 2027');
  await click(day('2027-03-11'));
  assert.equal(reported(view), '2027-03-11');
  assert.match(button.textContent, /2027-03-11/);
  await view.unmount();
});

test('DatePicker opens on the picked month and workdayOnly still disables weekends', async () => {
  const view = await mount(
    h(Harness, {
      control: DatePicker,
      ariaLabel: 'Menu day',
      initial: '2026-07-15',
      workdayOnly: true,
    }),
  );
  await click(view.container.querySelector('button'));
  const dialog = view.container.querySelector('[role="dialog"]');
  const day = (d) => dialog.querySelector(`[data-day="${d}"] button`);
  assert.ok(day('2026-07-15'), 'July 2026 is shown');
  assert.equal(day('2026-07-18').disabled, true, 'a Saturday');
  assert.equal(day('2026-07-17').disabled, false, 'a Friday');
  await view.unmount();
});
