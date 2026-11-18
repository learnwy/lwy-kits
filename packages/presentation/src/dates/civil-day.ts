// Calendar dates as `YYYY-MM-DD` text, the form a store keeps (a habit's done days, a focus
// session's date): validation, day arithmetic, the weekday, and "which day is it" on a zone's
// wall clocks. The field form of the same date is a `CivilDate` (`civil-date.ts`).
import { wallClock } from './zone-time';

/** A calendar date with no time or zone, as `YYYY-MM-DD` (ISO 8601 extended date). */
export type CivilDay = string;

/** 0 is Sunday … 6 is Saturday, as `Date.prototype.getUTCDay` counts. */
export type Weekday = 0 | 1 | 2 | 3 | 4 | 5 | 6;

const DAY_MS = 86_400_000;
const PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/;

const pad = (value: number, width: number) => String(value).padStart(width, '0');

/**
 * The day number of `day`: days since 1970-01-01. Civil arithmetic runs on UTC midnights, so a
 * daylight-saving change in the reader's zone never makes a day 23 or 25 hours long here.
 * `undefined` when `day` is not a real calendar date (2026-02-30, 2026-13-01).
 */
export function dayNumber(day: string): number | undefined {
  const match = PATTERN.exec(day);
  if (!match) return undefined;
  const [year, month, date] = [Number(match[1]), Number(match[2]), Number(match[3])];
  // `setUTCFullYear` rather than `Date.UTC`, which reads years 0–99 as 1900–1999.
  const back = new Date(0);
  back.setUTCFullYear(year, month - 1, date);
  if (back.getUTCFullYear() !== year || back.getUTCMonth() !== month - 1) return undefined;
  if (back.getUTCDate() !== date) return undefined;
  return back.getTime() / DAY_MS;
}

/** Whether `value` is a real calendar date written `YYYY-MM-DD`. */
export function isCivilDay(value: unknown): value is CivilDay {
  return typeof value === 'string' && dayNumber(value) !== undefined;
}

/** The civil day of a day number (the inverse of `dayNumber`). */
export function fromDayNumber(days: number): CivilDay {
  const date = new Date(days * DAY_MS);
  return `${pad(date.getUTCFullYear(), 4)}-${pad(date.getUTCMonth() + 1, 2)}-${pad(date.getUTCDate(), 2)}`;
}

/** `day` moved by `count` days (negative moves back). Throws a `RangeError` on an invalid day. */
export function addDays(day: CivilDay, count: number): CivilDay {
  const days = dayNumber(day);
  if (days === undefined) throw new RangeError(`not a civil day: ${day}`);
  return fromDayNumber(days + count);
}

/** The weekday of `day` (0 is Sunday). Throws a `RangeError` on an invalid day. */
export function weekday(day: CivilDay): Weekday {
  const days = dayNumber(day);
  if (days === undefined) throw new RangeError(`not a civil day: ${day}`);
  // 1970-01-01 was a Thursday (4); the modulo keeps days before 1970 non-negative.
  return ((((days + 4) % 7) + 7) % 7) as Weekday;
}

/** The calendar date at `instant` (Unix ms) on the wall clocks of the IANA zone `zone`. */
export function civilDayIn(instant: number, zone: string): CivilDay {
  const { year, month, day } = wallClock(zone, instant);
  return `${pad(year, 4)}-${pad(month, 2)}-${pad(day, 2)}`;
}

/** The UTC midnight of `day` as a `Date`, for `Intl` formatting with `timeZone: 'UTC'`. */
export function dayDate(day: CivilDay): Date {
  return new Date((dayNumber(day) ?? 0) * DAY_MS);
}
