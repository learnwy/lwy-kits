// Calendar dates as text and month arithmetic. The cases were the pages' own (age-calc,
// habit-grid, reading-plan, workdays, countdown, subscriptions, bmi-tdee, canteen, the web app),
// copied here when their formatters moved into the kit.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  addMonths,
  daysInMonth,
  formatCivilDay,
  formatCivilDayRange,
  isLeapYear,
  weekdayName,
  weekdayNames,
} from '@learnwy/presentation';
import { daysInMonth as uiDaysInMonth } from '@learnwy/ui/time';

/** The runtime's own text for a UTC date, so ICU spacing differences do not matter. */
const intl = (locale, options, y, m, d) =>
  new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' }).format(Date.UTC(y, m - 1, d));

test('each style writes the parts it names', () => {
  assert.equal(formatCivilDay('en-US', '2026-10-20'), 'Oct 20, 2026');
  assert.equal(formatCivilDay('en-US', '2026-10-20', 'medium'), 'Oct 20, 2026');
  assert.equal(formatCivilDay('en-US', '2026-10-20', 'month-day'), 'Oct 20');
  assert.equal(formatCivilDay('en-US', '2026-10-21', 'weekday-month-day'), 'Wed, Oct 21');
  assert.equal(formatCivilDay('en-US', '2026-10-16', 'weekday-date'), 'Fri, Oct 16, 2026');
  assert.equal(formatCivilDay('en-US', '1990-03-10', 'weekday-date'), 'Sat, Mar 10, 1990');
  assert.equal(formatCivilDay('en-US', '1990-03-10', 'weekday'), 'Saturday');
  assert.equal(formatCivilDay('en-US', '2026-10-01', 'month'), 'Oct');
  assert.equal(formatCivilDay('en-US', '2026-10-01', 'month-year'), 'October 2026');
  assert.equal(formatCivilDay('en-US', '2000-02-29', 'month-day'), 'Feb 29');
});

test('the date is the same in any language and on any machine zone', () => {
  assert.equal(
    formatCivilDay('zh-Hans', '2026-01-01', 'medium'),
    intl('zh-Hans', { dateStyle: 'medium' }, 2026, 1, 1),
  );
  assert.equal(
    formatCivilDay('zh-Hans', '2026-12-31', 'weekday-date'),
    intl(
      'zh-Hans',
      { weekday: 'short', year: 'numeric', month: 'short', day: 'numeric' },
      2026,
      12,
      31,
    ),
  );
});

test('a run of days is one range, or the one day', () => {
  assert.equal(formatCivilDayRange('en-US', '2026-10-01', '2026-10-01'), 'Thu, Oct 1');
  const range = formatCivilDayRange('en-US', '2026-10-01', '2026-10-07');
  assert.match(range, /^Thu, Oct 1\s–\sWed, Oct 7$/);
});

test('weekday names count from Sunday, in either width', () => {
  assert.equal(weekdayName('en-US', 0), 'Sunday');
  assert.equal(weekdayName('en-US', 6, 'long'), 'Saturday');
  assert.equal(weekdayName('en-US', 3, 'short'), 'Wed');
  assert.deepEqual(weekdayNames('en-US', 1), ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun']);
  assert.deepEqual(weekdayNames('en-US', 0, 'long').slice(0, 2), ['Sunday', 'Monday']);
});

test('leap years and month lengths follow the Gregorian calendar', () => {
  assert.equal(isLeapYear(2000), true);
  assert.equal(isLeapYear(1900), false);
  assert.equal(isLeapYear(2024), true);
  assert.equal(isLeapYear(2026), false);
  assert.equal(daysInMonth(2000, 2), 29);
  assert.equal(daysInMonth(1900, 2), 28);
  assert.equal(daysInMonth(2023, 4), 30);
  assert.equal(daysInMonth(2023, 12), 31);
  // The UI kit's re-export is the same function until it is dropped.
  assert.equal(uiDaysInMonth, daysInMonth);
});

test('adding months clamps the day to the end of a shorter month', () => {
  assert.deepEqual(addMonths({ year: 2026, month: 1, day: 31 }, 1), {
    year: 2026,
    month: 2,
    day: 28,
  });
  assert.deepEqual(addMonths({ year: 2024, month: 1, day: 31 }, 1), {
    year: 2024,
    month: 2,
    day: 29,
  });
  assert.deepEqual(addMonths({ year: 2026, month: 11, day: 30 }, 3), {
    year: 2027,
    month: 2,
    day: 28,
  });
  assert.deepEqual(addMonths({ year: 2026, month: 3, day: 31 }, -1), {
    year: 2026,
    month: 2,
    day: 28,
  });
  assert.deepEqual(addMonths({ year: 2026, month: 1, day: 15 }, -13), {
    year: 2024,
    month: 12,
    day: 15,
  });
  assert.deepEqual(addMonths({ year: 2026, month: 5, day: 31 }, 0), {
    year: 2026,
    month: 5,
    day: 31,
  });
});
