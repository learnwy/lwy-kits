// The kit's one owner of time wording: a relative phrase ("3 minutes ago") and an absolute
// instant with its time zone, both through `Intl` with the locale and the current time passed in
// (code rule 4), never read from the environment. Framework-free; `RelativeTime` renders them.
import type { Locale } from '@learnwy/presentation';
import type { Instant, InstantOptions } from './types';

/** `value` as Unix milliseconds; `NaN` when it names no time (an unparsable string). */
export function instantMs(value: Instant): number {
  if (value instanceof Date) return value.getTime();
  if (typeof value === 'number') return value;
  return Date.parse(value);
}

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const WEEK = 7 * DAY;
const MONTH = 30 * DAY;
const YEAR = 365 * DAY;

/** The largest unit whose threshold the distance reaches, with that unit's length. */
const UNITS: readonly [Intl.RelativeTimeFormatUnit, number][] = [
  ['year', YEAR],
  ['month', MONTH],
  ['week', WEEK],
  ['day', DAY],
  ['hour', HOUR],
  ['minute', MINUTE],
];

const relativeFormats = new Map<Locale, Intl.RelativeTimeFormat>();
const instantFormats = new Map<string, Intl.DateTimeFormat>();

function relativeFormat(locale: Locale): Intl.RelativeTimeFormat {
  let format = relativeFormats.get(locale);
  if (format === undefined) {
    format = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
    relativeFormats.set(locale, format);
  }
  return format;
}

/**
 * `then` relative to `now` in `locale`: "now" within a minute, then the largest whole unit
 * (minutes, hours, days, weeks, months, years), past or future ("in 2 days"). An instant that
 * names no time yields `''`.
 */
export function formatRelative(then: Instant, now: number, locale: Locale): string {
  const at = instantMs(then);
  if (!Number.isFinite(at)) return '';
  const delta = at - now;
  const distance = Math.abs(delta);
  const format = relativeFormat(locale);
  for (const [unit, length] of UNITS) {
    if (distance >= length) return format.format(Math.trunc(delta / length), unit);
  }
  return format.format(0, 'second');
}

/**
 * `then` as an absolute date and time in `locale` that names its time zone (`zone`, an IANA
 * name; the runtime's zone when absent), e.g. "Oct 17, 2026, 9:05 AM UTC". An instant that names
 * no time yields `''`.
 */
export function formatInstant(
  then: Instant,
  locale: Locale,
  { zone, seconds = false, hourCycle }: InstantOptions = {},
): string {
  const at = instantMs(then);
  if (!Number.isFinite(at)) return '';
  const key = `${locale}|${zone ?? ''}|${seconds}|${hourCycle ?? ''}`;
  let format = instantFormats.get(key);
  if (format === undefined) {
    format = new Intl.DateTimeFormat(locale, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: '2-digit',
      second: seconds ? '2-digit' : undefined,
      timeZone: zone,
      timeZoneName: 'short',
      hourCycle,
    });
    instantFormats.set(key, format);
  }
  return format.format(at);
}
