import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  addDays,
  civilDayIn,
  dayDifference,
  dayNumber,
  formatCivilDate,
  formatClockTime,
  formatOffset,
  formatTimeOfDay,
  hasTransition,
  hostTimeZone,
  isCivilDay,
  isTimeZone,
  knownTimeZones,
  offsetMinutes,
  parseCivilDate,
  parseClockTime,
  shiftDate,
  wallClock,
  weekday,
  zoneDay,
  zonedInstant,
} from '@learnwy/presentation';

const iso = (instant) => new Date(instant).toISOString();
const at = (year, month, day, hour, minute = 0) => ({ year, month, day, hour, minute });
/** The date and time fields of a wall clock, without seconds and weekday. */
const minuteOf = ({ year, month, day, hour, minute }) => ({ year, month, day, hour, minute });

test('offsets follow DST in New York, London, and Lord Howe (30-minute DST); none in Kolkata', () => {
  assert.equal(offsetMinutes('America/New_York', Date.UTC(2026, 0, 15)), -300);
  assert.equal(offsetMinutes('America/New_York', Date.UTC(2026, 6, 15)), -240);
  assert.equal(offsetMinutes('Europe/London', Date.UTC(2026, 6, 15)), 60);
  assert.equal(offsetMinutes('Australia/Lord_Howe', Date.UTC(2026, 0, 15)), 660);
  assert.equal(offsetMinutes('Australia/Lord_Howe', Date.UTC(2026, 6, 15)), 630);
  assert.equal(offsetMinutes('Asia/Kolkata', Date.UTC(2026, 6, 15)), 330);
  assert.equal(offsetMinutes('Asia/Kathmandu', Date.UTC(2026, 6, 15)), 345);
  assert.equal(offsetMinutes('UTC', Date.UTC(2026, 6, 15)), 0);
  // A sub-minute instant reads the same offset (the reading is floored to the second).
  assert.equal(offsetMinutes('Asia/Kolkata', Date.UTC(2026, 6, 15, 10, 20, 30, 999)), 330);
});

test('the wall clock carries seconds and the weekday (2026-10-18 is a Sunday)', () => {
  assert.deepEqual(wallClock('Asia/Shanghai', Date.UTC(2026, 9, 17, 16, 5, 9)), {
    year: 2026,
    month: 10,
    day: 18,
    hour: 0,
    minute: 5,
    second: 9,
    weekday: 0,
  });
});

test('spring forward: 2026-03-08 in New York has 23 hours; 02:30 does not exist', () => {
  const day = zoneDay('America/New_York', { year: 2026, month: 3, day: 8 });
  assert.equal(day.hours, 23);
  assert.equal(iso(day.start), '2026-03-08T05:00:00.000Z');
  assert.equal(hasTransition('America/New_York', day), true);
  const gap = zonedInstant('America/New_York', at(2026, 3, 8, 2, 30));
  assert.equal(gap.kind, 'gap');
  assert.equal(iso(gap.instant), '2026-03-08T07:30:00.000Z');
  assert.deepEqual(minuteOf(wallClock('America/New_York', gap.instant)), at(2026, 3, 8, 3, 30));
  // The minutes either side are exact.
  const before = zonedInstant('America/New_York', at(2026, 3, 8, 1, 59));
  assert.deepEqual([before.kind, iso(before.instant)], ['exact', '2026-03-08T06:59:00.000Z']);
  const after = zonedInstant('America/New_York', at(2026, 3, 8, 3, 0));
  assert.deepEqual([after.kind, iso(after.instant)], ['exact', '2026-03-08T07:00:00.000Z']);
});

test('fall back: 2026-11-01 in New York has 25 hours; 01:30 happens twice', () => {
  const day = zoneDay('America/New_York', { year: 2026, month: 11, day: 1 });
  assert.equal(day.hours, 25);
  const twice = zonedInstant('America/New_York', at(2026, 11, 1, 1, 30));
  assert.equal(twice.kind, 'ambiguous');
  assert.equal(iso(twice.instant), '2026-11-01T05:30:00.000Z');
  assert.equal(iso(twice.later ?? 0), '2026-11-01T06:30:00.000Z');
});

test('an ordinary day has 24 hours and no transition', () => {
  const day = zoneDay('Asia/Shanghai', { year: 2026, month: 10, day: 18 });
  assert.equal(day.hours, 24);
  assert.equal(hasTransition('Asia/Shanghai', day), false);
});

test('London changes on the last Sunday of March, three weeks after New York', () => {
  assert.equal(zoneDay('Europe/London', { year: 2026, month: 3, day: 8 }).hours, 24);
  assert.equal(zoneDay('Europe/London', { year: 2026, month: 3, day: 29 }).hours, 23);
  assert.equal(zoneDay('Europe/London', { year: 2026, month: 10, day: 25 }).hours, 25);
  assert.equal(zoneDay('Australia/Lord_Howe', { year: 2026, month: 4, day: 5 }).hours, 24.5);
  // Between the two changes New York is 4 hours behind London, not 5.
  const meeting = zonedInstant('Europe/London', at(2026, 3, 16, 15)).instant;
  assert.deepEqual(minuteOf(wallClock('America/New_York', meeting)), at(2026, 3, 16, 11));
});

test('a day whose midnight is skipped starts at 01:00 (Santiago, 2026-09-06)', () => {
  const day = zoneDay('America/Santiago', { year: 2026, month: 9, day: 6 });
  assert.deepEqual(minuteOf(wallClock('America/Santiago', day.start)), at(2026, 9, 6, 1));
  assert.equal(day.hours, 23);
});

test('crossing the date line: 09:00 in Kiritimati (UTC+14) is the previous day in Honolulu', () => {
  const instant = zonedInstant('Pacific/Kiritimati', at(2026, 6, 2, 9)).instant;
  assert.deepEqual(minuteOf(wallClock('Pacific/Honolulu', instant)), at(2026, 6, 1, 9));
  assert.equal(
    dayDifference({ year: 2026, month: 6, day: 2 }, { year: 2026, month: 6, day: 1 }),
    -1,
  );
});

test('offsets read with or without the UTC prefix, with a real minus sign', () => {
  assert.equal(formatOffset(330), 'UTC+05:30');
  assert.equal(formatOffset(-210), 'UTC\u{2212}03:30');
  assert.equal(formatOffset(0), 'UTC\u{b1}00:00');
  assert.equal(formatOffset(345, { prefix: false }), '+05:45');
  assert.equal(formatOffset(-600, { prefix: false }), '\u{2212}10:00');
});

test('dates and clock times parse only when real, and print zero-padded', () => {
  assert.deepEqual(parseCivilDate('2028-02-29'), { year: 2028, month: 2, day: 29 });
  assert.equal(parseCivilDate('2026-02-29'), undefined);
  assert.equal(parseCivilDate('2026-13-01'), undefined);
  assert.equal(parseCivilDate('26-1-1'), undefined);
  assert.equal(formatCivilDate({ year: 33, month: 1, day: 5 }), '0033-01-05');
  assert.deepEqual(parseCivilDate('0033-01-05'), { year: 33, month: 1, day: 5 });
  assert.deepEqual(parseClockTime(' 9:05 '), { hour: 9, minute: 5 });
  assert.equal(parseClockTime('24:00'), undefined);
  assert.equal(parseClockTime('12:60'), undefined);
  assert.equal(formatClockTime({ hour: 7, minute: 3 }), '07:03');
  // A time of day on the person's clock, in their language; midnight and noon included.
  assert.equal(formatTimeOfDay({ hour: 21, minute: 30 }, 'en', 'h23'), '21:30');
  assert.match(formatTimeOfDay({ hour: 21, minute: 30 }, 'en', 'h12'), /^9:30\sPM$/);
  assert.match(formatTimeOfDay({ hour: 0, minute: 5 }, 'en', 'h12'), /^12:05\sAM$/);
  assert.equal(formatTimeOfDay({ hour: 0, minute: 5 }, 'zh-CN', 'h23'), '00:05');
  assert.notEqual(
    formatTimeOfDay({ hour: 21, minute: 30 }, 'zh-CN', 'h12'),
    formatTimeOfDay({ hour: 21, minute: 30 }, 'zh-CN', 'h23'),
  );
  assert.deepEqual(shiftDate({ year: 2026, month: 12, day: 31 }, 1), {
    year: 2027,
    month: 1,
    day: 1,
  });
  assert.deepEqual(shiftDate({ year: 2024, month: 3, day: 1 }, -1), {
    year: 2024,
    month: 2,
    day: 29,
  });
});

test('zones: unknown ids are refused; the list holds UTC and real zones, sorted', () => {
  assert.equal(isTimeZone('Mars/Olympus_Mons'), false);
  assert.equal(isTimeZone('Asia/Shanghai'), true);
  const zones = knownTimeZones();
  assert.ok(zones.includes('UTC'));
  assert.ok(zones.includes('Europe/London'));
  assert.deepEqual(zones, [...zones].sort());
  assert.equal(new Set(zones).size, zones.length, 'no zone is listed twice');
  assert.equal(isTimeZone(hostTimeZone()), true);
});

test('only real calendar dates written YYYY-MM-DD are civil days', () => {
  for (const day of ['2026-10-17', '2024-02-29', '1999-12-31', '0001-01-01']) {
    assert.equal(isCivilDay(day), true, day);
  }
  for (const value of [
    '2026-02-29',
    '2026-13-01',
    '2026-04-31',
    '2026-1-05',
    '20261017',
    7,
    null,
  ]) {
    assert.equal(isCivilDay(value), false, String(value));
  }
});

test('adding days crosses month, year, and leap-day boundaries', () => {
  assert.equal(addDays('2026-01-31', 1), '2026-02-01');
  assert.equal(addDays('2026-12-31', 1), '2027-01-01');
  assert.equal(addDays('2027-01-01', -1), '2026-12-31');
  assert.equal(addDays('2024-02-28', 1), '2024-02-29');
  assert.equal(addDays('2024-03-01', -1), '2024-02-29');
  assert.equal(addDays('2026-10-17', -83), '2026-07-26');
  assert.throws(() => addDays('2026-02-30', 1), RangeError);
});

test('day arithmetic ignores daylight-saving changes', () => {
  // New York springs forward on 2026-03-08 and falls back on 2026-11-01.
  assert.equal(addDays('2026-03-07', 2), '2026-03-09');
  assert.equal(addDays('2026-11-02', -2), '2026-10-31');
  assert.equal((dayNumber('2026-03-09') ?? 0) - (dayNumber('2026-03-07') ?? 0), 2);
});

test('weekdays count from Sunday, before and after 1970', () => {
  assert.equal(weekday('2026-10-17'), 6);
  assert.equal(weekday('2026-10-18'), 0);
  assert.equal(weekday('1970-01-01'), 4);
  assert.equal(weekday('1969-12-28'), 0);
  assert.throws(() => weekday('2026-02-30'), RangeError);
});

test("today is the date on the reader's own wall clock", () => {
  const instant = Date.UTC(2026, 9, 16, 20, 30); // 2026-10-16 20:30 UTC
  assert.equal(civilDayIn(instant, 'UTC'), '2026-10-16');
  assert.equal(civilDayIn(instant, 'Asia/Shanghai'), '2026-10-17');
  assert.equal(civilDayIn(instant, 'America/Los_Angeles'), '2026-10-16');
  assert.equal(civilDayIn(Date.UTC(2026, 0, 1, 2), 'America/New_York'), '2025-12-31');
});
