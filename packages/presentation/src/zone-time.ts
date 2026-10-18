// Wall clocks in IANA time zones through the platform's `Intl` data: no time-zone library and no
// network. Instants are Unix milliseconds. A wall-clock time maps to an instant as `exact`,
// `ambiguous` (it happens twice, at a fall-back change), or `gap` (the clocks skip it).
import { type CivilDate, shiftDate } from './civil-date';

/** A wall-clock time on a calendar date, with no zone, to the minute. */
export interface CivilDateTime extends CivilDate {
  hour: number;
  minute: number;
}

/** What a clock in one zone reads: `month` 1–12, `weekday` 0 (Sunday) … 6 (Saturday). */
export interface WallClock extends CivilDateTime {
  second: number;
  weekday: number;
}

/**
 * How a wall-clock time maps to an instant in a zone: `exact` once; `gap` when the clocks skip it
 * (spring forward), resolved forward by the length of the gap like Temporal's `compatible`;
 * `ambiguous` when it occurs twice (fall back), resolved to the earlier one.
 */
export type WallTimeKind = 'exact' | 'gap' | 'ambiguous';

export interface ZonedInstant {
  /** Unix milliseconds. */
  instant: number;
  kind: WallTimeKind;
  /** `ambiguous`: the later of the two instants. */
  later?: number;
}

/** One calendar day in a zone: its first instant, the next day's, and how many hours it has. */
export interface ZoneDay {
  start: number;
  end: number;
  /** 24 on most days; 23 or 25 (or 23.5 …) on a transition day. */
  hours: number;
}

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

const WEEKDAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const readers = new Map<string, Intl.DateTimeFormat>();

/** One numeric reader per zone, reused: building them dominates the cost of a grid of times. */
function reader(zone: string): Intl.DateTimeFormat {
  let format = readers.get(zone);
  if (format === undefined) {
    format = new Intl.DateTimeFormat('en-US', {
      timeZone: zone,
      hourCycle: 'h23',
      year: 'numeric',
      month: 'numeric',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      weekday: 'short',
    });
    readers.set(zone, format);
  }
  return format;
}

/** Whether `zone` is an IANA zone this runtime knows. */
export function isTimeZone(zone: string): boolean {
  try {
    reader(zone);
    return true;
  } catch {
    return false;
  }
}

/** The wall clock in `zone` at `instant` (Unix ms), to the second. */
export function wallClock(zone: string, instant: number): WallClock {
  const parts: Record<string, string> = {};
  for (const part of reader(zone).formatToParts(instant)) parts[part.type] = part.value;
  return {
    year: Number(parts.year),
    month: Number(parts.month),
    day: Number(parts.day),
    // Some engines write midnight as hour 24 even under `h23`.
    hour: Number(parts.hour) % 24,
    minute: Number(parts.minute),
    second: Number(parts.second),
    weekday: WEEKDAYS.indexOf(parts.weekday),
  };
}

/** The zone's offset from UTC at `instant`, in minutes (east positive). */
export function offsetMinutes(zone: string, instant: number): number {
  const w = wallClock(zone, instant);
  const asUtc = Date.UTC(w.year, w.month - 1, w.day, w.hour, w.minute, w.second);
  return Math.round((asUtc - Math.floor(instant / SECOND) * SECOND) / MINUTE);
}

const sameWall = (a: CivilDateTime, b: CivilDateTime) =>
  a.year === b.year &&
  a.month === b.month &&
  a.day === b.day &&
  a.hour === b.hour &&
  a.minute === b.minute;

/**
 * The instant a wall-clock time names in `zone`. Offsets are sampled a day before, at, and a day
 * after it (no zone changes its offset twice within two days), and each is tried: one fit is
 * exact, two are a repeated hour, none is a skipped hour.
 */
export function zonedInstant(zone: string, civil: CivilDateTime): ZonedInstant {
  const local = Date.UTC(civil.year, civil.month - 1, civil.day, civil.hour, civil.minute);
  const before = offsetMinutes(zone, local - DAY);
  const offsets = new Set([before, offsetMinutes(zone, local), offsetMinutes(zone, local + DAY)]);
  const fits = [...offsets]
    .map((offset) => local - offset * MINUTE)
    .filter((instant) => sameWall(wallClock(zone, instant), civil))
    .sort((a, b) => a - b);
  if (fits.length === 1) return { instant: fits[0], kind: 'exact' };
  if (fits.length >= 2)
    return { instant: fits[0], kind: 'ambiguous', later: fits[fits.length - 1] };
  // In a gap the earlier offset still applies just before it; reading the time with that offset
  // lands as far past the gap as the time was into it (02:30 → 03:30 for a one-hour gap).
  return { instant: local - before * MINUTE, kind: 'gap' };
}

/** A calendar day in `zone` and its real length (23 or 25 hours across a DST change). */
export function zoneDay(zone: string, date: CivilDate): ZoneDay {
  const start = zonedInstant(zone, { ...date, hour: 0, minute: 0 }).instant;
  const end = zonedInstant(zone, { ...shiftDate(date, 1), hour: 0, minute: 0 }).instant;
  return { start, end, hours: (end - start) / HOUR };
}

/** Whether the zone's offset changes between the start and the end of the day. */
export function hasTransition(zone: string, day: ZoneDay): boolean {
  return offsetMinutes(zone, day.start) !== offsetMinutes(zone, day.end - MINUTE);
}

export interface OffsetFormatOptions {
  /** Default `true`: `UTC+05:30`; `false` writes the offset alone, `+05:30`. */
  prefix?: boolean;
}

/**
 * A UTC offset in minutes as text: `UTC+05:30`, `UTC−03:00` (a minus sign, not a hyphen), and
 * `UTC±00:00` for zero; without the prefix, `+05:30`, `−03:00`, `±00:00`.
 */
export function formatOffset(minutes: number, { prefix = true }: OffsetFormatOptions = {}): string {
  const sign = minutes > 0 ? '+' : minutes < 0 ? '\u{2212}' : '\u{b1}';
  const abs = Math.abs(minutes);
  const hh = String(Math.floor(abs / 60)).padStart(2, '0');
  const mm = String(abs % 60).padStart(2, '0');
  return `${prefix ? 'UTC' : ''}${sign}${hh}:${mm}`;
}

// `Intl.supportedValuesOf` is ES2022; the shared lib is ES2020, so it is typed here.
const supportedValuesOf = (Intl as unknown as { supportedValuesOf?: (key: 'timeZone') => string[] })
  .supportedValuesOf;

/** The zones offered where the runtime cannot enumerate its own. */
const FALLBACK_ZONES = ['Asia/Shanghai', 'Asia/Tokyo', 'Europe/London', 'America/New_York'];

/** Every zone the runtime knows plus `UTC`, sorted by id, for a picker. */
export function knownTimeZones(): string[] {
  let zones: string[] = [];
  try {
    zones = supportedValuesOf?.('timeZone') ?? [];
  } catch {
    zones = [];
  }
  return [...new Set(['UTC', ...(zones.length > 0 ? zones : FALLBACK_ZONES)])].sort();
}

/**
 * The runtime's own zone, or `UTC` where it reports none. This reads the host environment: call
 * it once at the process edge (a page's entry) and pass the zone down, never inside logic.
 */
export function hostTimeZone(): string {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC';
  } catch {
    return 'UTC';
  }
}
