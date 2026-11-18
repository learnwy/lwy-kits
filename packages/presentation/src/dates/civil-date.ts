// Calendar dates as fields (`{ year, month, day }`) with no zone: the arithmetic runs on UTC
// midnights, so a daylight-saving change never makes a day 23 or 25 hours long here. The text
// form of the same date is a `CivilDay` (`civil-day.ts`).

/** A calendar date with no zone: month 1–12. */
export interface CivilDate {
  year: number;
  month: number;
  day: number;
}

const DAY_MS = 86_400_000;

/** `Date.UTC` of a date, with years 0–99 read as written rather than as 1900–1999. */
function utcMidnight({ year, month, day }: CivilDate): number {
  const date = new Date(0);
  date.setUTCFullYear(year, month - 1, day);
  return date.getTime();
}

/** The date `days` after `date` (negative goes back). */
export function shiftDate(date: CivilDate, days: number): CivilDate {
  const shifted = new Date(utcMidnight(date) + days * DAY_MS);
  return {
    year: shifted.getUTCFullYear(),
    month: shifted.getUTCMonth() + 1,
    day: shifted.getUTCDate(),
  };
}

/** Whole days from `a` to `b`. */
export function dayDifference(a: CivilDate, b: CivilDate): number {
  return Math.round((utcMidnight(b) - utcMidnight(a)) / DAY_MS);
}

/** Whether `year` is a leap year of the proleptic Gregorian calendar (2000 yes, 1900 no). */
export function isLeapYear(year: number): boolean {
  return (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
}

/** The days in `month` (1–12) of `year`, in the proleptic Gregorian calendar. */
export function daysInMonth(year: number, month: number): number {
  if (month === 2) return isLeapYear(year) ? 29 : 28;
  return month === 4 || month === 6 || month === 9 || month === 11 ? 30 : 31;
}

/**
 * `date` moved by `months` calendar months (negative goes back), the day clamped to the end of
 * a shorter month: 31 January plus one month is 28 February (29 in a leap year).
 */
export function addMonths(date: CivilDate, months: number): CivilDate {
  const index = date.year * 12 + (date.month - 1) + months;
  const year = Math.floor(index / 12);
  const month = index - year * 12 + 1;
  return { year, month, day: Math.min(date.day, daysInMonth(year, month)) };
}

const pad = (value: number, width = 2) => String(value).padStart(width, '0');

/** `YYYY-MM-DD` for a date. */
export function formatCivilDate(date: CivilDate): string {
  return `${pad(date.year, 4)}-${pad(date.month)}-${pad(date.day)}`;
}

/** `YYYY-MM-DD` as a real calendar date; `undefined` for any other text or a date that is not. */
export function parseCivilDate(text: string): CivilDate | undefined {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text.trim());
  if (!match) return undefined;
  const date = { year: Number(match[1]), month: Number(match[2]), day: Number(match[3]) };
  const check = shiftDate(date, 0);
  return check.year === date.year && check.month === date.month && check.day === date.day
    ? date
    : undefined;
}

/** A wall-clock time of day, 24-hour. */
export interface ClockTime {
  hour: number;
  minute: number;
}

/** `HH:MM` for a wall-clock time. */
export function formatClockTime({ hour, minute }: ClockTime): string {
  return `${pad(hour)}:${pad(minute)}`;
}

const timeOfDayFormats = new Map<string, Intl.DateTimeFormat>();

/**
 * A wall-clock time in `locale` on the person's clock (`hourCycle` from the global settings):
 * `9:30 PM` / `21:30` in English, the locale's own day period in other languages. A time of day
 * has no zone: it is formatted at a fixed
 * UTC date, so no zone or daylight-saving change can move it.
 */
export function formatTimeOfDay(
  { hour, minute }: ClockTime,
  locale: string,
  hourCycle: 'h12' | 'h23',
): string {
  const key = `${locale}|${hourCycle}`;
  let format = timeOfDayFormats.get(key);
  if (format === undefined) {
    // A 24-hour clock pads the hour (`00:05`); a 12-hour one does not (`12:05 AM`).
    format = new Intl.DateTimeFormat(locale, {
      hour: hourCycle === 'h23' ? '2-digit' : 'numeric',
      minute: '2-digit',
      hourCycle,
      timeZone: 'UTC',
    });
    timeOfDayFormats.set(key, format);
  }
  return format.format(Date.UTC(2000, 0, 1, hour, minute));
}

/** `H:MM` or `HH:MM` (24-hour) as a time of day; `undefined` for anything else. */
export function parseClockTime(text: string): ClockTime | undefined {
  const match = /^([01]?\d|2[0-3]):([0-5]\d)$/.exec(text.trim());
  return match ? { hour: Number(match[1]), minute: Number(match[2]) } : undefined;
}
