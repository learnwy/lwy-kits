// Calendar dates as the reader's language writes them. A civil date has no zone, so it is
// formatted at its UTC midnight with `timeZone: 'UTC'`: no zone or daylight-saving change in the
// reader's machine can move it to a neighbouring day. The formatters are cached per locale.
import { addDays, type CivilDay, dayDate, type Weekday } from './civil-day';

/**
 * Which parts of a date are written. In English: `medium` `Oct 20, 2026`; `month-day` `Oct 20`;
 * `weekday-month-day` `Tue, Oct 20`; `weekday-date` `Tue, Oct 20, 2026`; `weekday` `Tuesday`;
 * `month` `Oct`; `month-year` `October 2026`.
 */
export type CivilDayStyle =
  | 'medium'
  | 'month-day'
  | 'weekday-month-day'
  | 'weekday-date'
  | 'weekday'
  | 'month'
  | 'month-year';

/** The styles, and the short weekday name `weekdayName` writes. */
type FormatKind = CivilDayStyle | 'weekday-short';

const OPTIONS: Readonly<Record<FormatKind, Intl.DateTimeFormatOptions>> = {
  medium: { dateStyle: 'medium' },
  'month-day': { month: 'short', day: 'numeric' },
  'weekday-month-day': { weekday: 'short', month: 'short', day: 'numeric' },
  'weekday-date': { weekday: 'short', year: 'numeric', month: 'short', day: 'numeric' },
  weekday: { weekday: 'long' },
  'weekday-short': { weekday: 'short' },
  month: { month: 'short' },
  'month-year': { year: 'numeric', month: 'long' },
};

/** `formatRange` is ES2021 Intl; the kit compiles against ES2020. */
type RangeFormat = Intl.DateTimeFormat & { formatRange(start: Date, end: Date): string };

const formats = new Map<string, RangeFormat>();

function civilFormat(locale: string, style: FormatKind): RangeFormat {
  const key = `${locale}|${style}`;
  let format = formats.get(key);
  if (format === undefined) {
    format = new Intl.DateTimeFormat(locale, { ...OPTIONS[style], timeZone: 'UTC' }) as RangeFormat;
    formats.set(key, format);
  }
  return format;
}

/** `day` (`YYYY-MM-DD`) written in `locale` with the parts `style` names (default `medium`). */
export function formatCivilDay(
  locale: string,
  day: CivilDay,
  style: CivilDayStyle = 'medium',
): string {
  return civilFormat(locale, style).format(dayDate(day));
}

/**
 * The days `first` to `last` as one range in `locale` (`Thu, Oct 1 – Wed, Oct 7`), with the parts
 * `style` names (default `weekday-month-day`); the one day when they are the same.
 */
export function formatCivilDayRange(
  locale: string,
  first: CivilDay,
  last: CivilDay,
  style: CivilDayStyle = 'weekday-month-day',
): string {
  const format = civilFormat(locale, style);
  return first === last
    ? format.format(dayDate(first))
    : format.formatRange(dayDate(first), dayDate(last));
}

/** A Sunday, to count the weekdays from. */
const A_SUNDAY = '2026-10-18';

/** The name of `weekday` (0 is Sunday) in `locale`, `long` (`Sunday`, the default) or `short` (`Sun`). */
export function weekdayName(
  locale: string,
  weekday: Weekday,
  width: 'short' | 'long' = 'long',
): string {
  return civilFormat(locale, width === 'long' ? 'weekday' : 'weekday-short').format(
    dayDate(addDays(A_SUNDAY, weekday)),
  );
}

/** The seven weekday names in `locale` from `weekStart` (0 is Sunday), `short` by default. */
export function weekdayNames(
  locale: string,
  weekStart: Weekday,
  width: 'short' | 'long' = 'short',
): string[] {
  return Array.from({ length: 7 }, (_, i) =>
    weekdayName(locale, ((weekStart + i) % 7) as Weekday, width),
  );
}
