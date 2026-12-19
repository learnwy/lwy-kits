import assert from 'node:assert/strict';
import { test } from 'node:test';
import { load } from '#tests/support/dom.mjs';

// Typed dates and times (`@learnwy/ui/time`): digits formatted as they are typed with the caret
// kept, the ways people write a date read as `YYYY-MM-DD` (the region's order deciding a
// year-last date and naming the assumption), and impossible dates explained by their problem.
const {
  dateOrderOfLocale,
  daysInMonth,
  formatDateTyping,
  formatTimeTyping,
  normalizeWidth,
  readDateEntry,
  readerDateOrder,
  readTimeEntry,
} = await load('/src/time/index.ts');

const cjk = (...points) => String.fromCodePoint(...points);
const NIAN = cjk(0x5e74);
const YUE = cjk(0x6708);
const RI = cjk(0x65e5);
const HAO = cjk(0x53f7);

const ymd = { order: 'YMD' };
const dmy = { order: 'DMY' };
const mdy = { order: 'MDY' };
const date = (value, canonical = false) => ({ kind: 'date', value, canonical });

/** Types `keys` one at a time at the end of the field, as a reader would. */
function typeAtEnd(format, keys) {
  let state = { text: '', caret: 0 };
  for (const key of keys) {
    const text = state.text + key;
    state = format(text, text.length);
  }
  return state;
}

test('digits typed one by one get their separators as the next digit arrives', () => {
  assert.deepEqual(typeAtEnd(formatDateTyping, '1990'), { text: '1990', caret: 4 });
  assert.deepEqual(typeAtEnd(formatDateTyping, '19900'), { text: '1990-0', caret: 6 });
  assert.deepEqual(typeAtEnd(formatDateTyping, '199001'), { text: '1990-01', caret: 7 });
  assert.deepEqual(typeAtEnd(formatDateTyping, '1990012'), { text: '1990-01-2', caret: 9 });
  assert.deepEqual(typeAtEnd(formatDateTyping, '19900120'), { text: '1990-01-20', caret: 10 });
  // A ninth digit is left as typed, so the field shows the mistake rather than hiding it.
  assert.equal(typeAtEnd(formatDateTyping, '199001201').text, '1990-01-201');
});

test('a pasted digit run is formatted at once', () => {
  assert.deepEqual(formatDateTyping('19900120', 8), { text: '1990-01-20', caret: 10 });
});

test('Backspace is never stuck on an inserted separator', () => {
  assert.deepEqual(formatDateTyping('1990-01-', 8), { text: '1990-01-', caret: 8 });
  assert.deepEqual(formatDateTyping('1990-01', 7), { text: '1990-01', caret: 7 });
  assert.deepEqual(formatDateTyping('1990-', 5), { text: '1990-', caret: 5 });
  assert.deepEqual(formatDateTyping('1990', 4), { text: '1990', caret: 4 });
});

test('the caret stays after the same digit when the text is regrouped', () => {
  // A digit typed into the year pushes the rest along; the caret follows the typed digit.
  assert.deepEqual(formatDateTyping('19990-01', 3), { text: '1999-00-1', caret: 3 });
  // Replacing a year digit: delete the 9 of 1990-01-20, then type 8 in its place.
  assert.deepEqual(formatDateTyping('190-01-20', 1), { text: '1900-12-0', caret: 1 });
  assert.deepEqual(formatDateTyping('18900-12-0', 2), { text: '1890-01-20', caret: 2 });
});

test('other date shapes are left as typed for the reader to finish', () => {
  const shapes = ['1990/1/20', '20.01.1990', '1990-1-20', '20-01-1990', '01/20/1990'];
  for (const text of [...shapes, `1990${NIAN}1`]) {
    assert.deepEqual(formatDateTyping(text, 2), { text, caret: 2 });
  }
});

test('full-width digits and separators from an input method count as ASCII', () => {
  assert.equal(normalizeWidth(cjk(0xff11, 0xff19, 0xff19, 0xff10, 0xff0f, 0xff11)), '1990/1');
  assert.deepEqual(
    formatDateTyping(cjk(0xff11, 0xff19, 0xff19, 0xff10, 0xff10, 0xff11, 0xff12, 0xff10), 8),
    { text: '1990-01-20', caret: 10 },
  );
  assert.deepEqual(readTimeEntry(cjk(0xff12, 0xff11, 0xff1a, 0xff13, 0xff10)), {
    kind: 'time',
    value: '21:30',
    canonical: true,
  });
});

test('year-first shapes read as the civil date', () => {
  assert.deepEqual(readDateEntry('1990-01-20', ymd), date('1990-01-20', true));
  assert.deepEqual(readDateEntry('19900120', ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry('1990/1/20', ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry('1990.1.20', ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry(' 1990 1 20 ', ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry('1990-1-20', mdy), date('1990-01-20'));
});

test('Chinese-style dates read with or without the day mark', () => {
  assert.deepEqual(readDateEntry(`1990${NIAN}1${YUE}20${RI}`, ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry(`1990 ${NIAN} 1 ${YUE} 20 ${HAO}`, ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry(`1990${NIAN}1${YUE}20`, ymd), date('1990-01-20'));
  assert.deepEqual(readDateEntry(`1990${NIAN}`, ymd), { kind: 'partial' });
  assert.deepEqual(readDateEntry(`1990${NIAN}1${YUE}`, ymd), { kind: 'partial' });
  assert.deepEqual(readDateEntry(`90${NIAN}1${YUE}20${RI}`, ymd), {
    kind: 'invalid',
    problem: { kind: 'year' },
  });
});

test('a year-last date is decided by a number over 12, else by the reader order', () => {
  assert.deepEqual(readDateEntry('20/01/1990', mdy), date('1990-01-20'));
  assert.deepEqual(readDateEntry('01/20/1990', dmy), date('1990-01-20'));
  assert.deepEqual(readDateEntry('5/5/1990', mdy), date('1990-05-05'));
  assert.deepEqual(readDateEntry('03/04/1990', mdy), {
    kind: 'date',
    value: '1990-03-04',
    canonical: false,
    assumed: 'MDY',
  });
  assert.deepEqual(readDateEntry('03/04/1990', dmy), {
    kind: 'date',
    value: '1990-04-03',
    canonical: false,
    assumed: 'DMY',
  });
  // A year-first region writing the year last is read day first.
  assert.equal(readDateEntry('03.04.1990', ymd).assumed, 'DMY');
  assert.deepEqual(readDateEntry('13/14/1990', dmy), {
    kind: 'invalid',
    problem: { kind: 'month', month: 14 },
  });
});

test('the start of a date is partial while it is being typed', () => {
  for (const text of ['1', '1990', '1990-0', '1990-01-2', '1990/1', '1990/1/', '20/1', '20/1/19']) {
    assert.deepEqual(readDateEntry(text, dmy), { kind: 'partial' }, text);
  }
  assert.deepEqual(readDateEntry('   ', dmy), { kind: 'empty' });
});

test('a date that does not exist says why', () => {
  assert.deepEqual(readDateEntry('1990-02-30', ymd), {
    kind: 'invalid',
    problem: { kind: 'day', year: 1990, month: 2, day: 30, days: 28 },
  });
  assert.deepEqual(readDateEntry('2024-02-29', ymd), date('2024-02-29', true));
  assert.deepEqual(readDateEntry('31/04/1990', dmy), {
    kind: 'invalid',
    problem: { kind: 'day', year: 1990, month: 4, day: 31, days: 30 },
  });
  assert.deepEqual(readDateEntry('1990-00-10', ymd), {
    kind: 'invalid',
    problem: { kind: 'month', month: 0 },
  });
  // A month that cannot be one is reported as soon as both digits are in.
  assert.deepEqual(readDateEntry('1990-13', ymd), {
    kind: 'invalid',
    problem: { kind: 'month', month: 13 },
  });
  for (const text of ['199001201', '1990-01-20-1', 'yesterday', '20/1/90x']) {
    assert.deepEqual(readDateEntry(text, ymd), {
      kind: 'invalid',
      problem: { kind: 'unreadable' },
    });
  }
});

test('min and max are inclusive and name the bound that was crossed', () => {
  const range = { order: 'YMD', min: '1900-01-01', max: '2026-10-21' };
  assert.deepEqual(readDateEntry('1900-01-01', range), date('1900-01-01', true));
  assert.deepEqual(readDateEntry('2026-10-21', range), date('2026-10-21', true));
  assert.deepEqual(readDateEntry('1899-12-31', range), {
    kind: 'out-of-range',
    value: '1899-12-31',
    bound: 'min',
    limit: '1900-01-01',
  });
  assert.deepEqual(readDateEntry('2026/10/22', range), {
    kind: 'out-of-range',
    value: '2026-10-22',
    bound: 'max',
    limit: '2026-10-21',
  });
});

test('the reader order comes from the region, else from the locale', () => {
  assert.equal(dateOrderOfLocale('en-US'), 'MDY');
  assert.equal(dateOrderOfLocale('en-GB'), 'DMY');
  assert.equal(dateOrderOfLocale('de-DE'), 'DMY');
  assert.equal(dateOrderOfLocale('zh-CN'), 'YMD');
  assert.equal(dateOrderOfLocale('ja-JP'), 'YMD');
  // An English reader in Germany writes the day first; one in the US the month first.
  assert.equal(readerDateOrder('DE', 'en'), 'DMY');
  assert.equal(readerDateOrder('US', 'zh-CN'), 'MDY');
  // A year-first country decides nothing for a year-last date: the language does.
  assert.equal(readerDateOrder('CN', 'en-GB'), 'DMY');
  assert.equal(readerDateOrder('ZZ', 'en-US'), 'MDY');
});

test('month lengths follow the Gregorian leap rule', () => {
  assert.equal(daysInMonth(2000, 2), 29);
  assert.equal(daysInMonth(1900, 2), 28);
  assert.equal(daysInMonth(2024, 2), 29);
  assert.equal(daysInMonth(2023, 4), 30);
  assert.equal(daysInMonth(2023, 12), 31);
});

test('time digits get their colon as the first minute digit arrives', () => {
  assert.deepEqual(typeAtEnd(formatTimeTyping, '2'), { text: '2', caret: 1 });
  assert.deepEqual(typeAtEnd(formatTimeTyping, '21'), { text: '21', caret: 2 });
  assert.deepEqual(typeAtEnd(formatTimeTyping, '213'), { text: '21:3', caret: 4 });
  assert.deepEqual(typeAtEnd(formatTimeTyping, '2130'), { text: '21:30', caret: 5 });
  // An hour from 3 to 9 has one digit.
  assert.deepEqual(typeAtEnd(formatTimeTyping, '930'), { text: '9:30', caret: 4 });
  assert.deepEqual(typeAtEnd(formatTimeTyping, '0930'), { text: '09:30', caret: 5 });
  // Backspace over the colon, and a colon the reader typed after a one-digit hour.
  assert.deepEqual(formatTimeTyping('21:', 3), { text: '21:', caret: 3 });
  assert.deepEqual(formatTimeTyping('1:30', 4), { text: '1:30', caret: 4 });
  assert.deepEqual(formatTimeTyping('9:30 pm', 7), { text: '9:30 pm', caret: 7 });
});

test('a typed time reads as HH:mm, and an hour or minute that cannot be one says so', () => {
  const time = (value, canonical = false) => ({ kind: 'time', value, canonical });
  assert.deepEqual(readTimeEntry('21:30'), time('21:30', true));
  assert.deepEqual(readTimeEntry('2130'), time('21:30'));
  assert.deepEqual(readTimeEntry('9:30'), time('09:30'));
  assert.deepEqual(readTimeEntry('930'), time('09:30'));
  assert.deepEqual(readTimeEntry('9.30'), time('09:30'));
  assert.deepEqual(readTimeEntry('9 30'), time('09:30'));
  assert.deepEqual(readTimeEntry('9:30 PM'), time('21:30'));
  assert.deepEqual(readTimeEntry('12:05 am'), time('00:05'));
  assert.deepEqual(readTimeEntry('12pm'), time('12:00'));
  // A bare hour with its mark is a whole time, with or without a space before the mark.
  assert.deepEqual(readTimeEntry('11 pm'), time('23:00'));
  assert.deepEqual(readTimeEntry('7 pm'), time('19:00'));
  assert.deepEqual(readTimeEntry('7 a.m.'), time('07:00'));
  assert.deepEqual(readTimeEntry('12 am'), time('00:00'));
  for (const text of ['2', '21', '21:', '21 ', '9:', '21:3', '9:3pm']) {
    assert.deepEqual(readTimeEntry(text), { kind: 'partial' }, text);
  }
  assert.deepEqual(readTimeEntry(''), { kind: 'empty' });
  assert.deepEqual(readTimeEntry('25'), { kind: 'invalid', problem: { kind: 'hour', hour: 25 } });
  assert.deepEqual(readTimeEntry('13 pm'), {
    kind: 'invalid',
    problem: { kind: 'hour', hour: 13 },
  });
  assert.deepEqual(readTimeEntry('21:75'), {
    kind: 'invalid',
    problem: { kind: 'minute', minute: 75 },
  });
  assert.deepEqual(readTimeEntry('noon'), { kind: 'invalid', problem: { kind: 'unreadable' } });
});
