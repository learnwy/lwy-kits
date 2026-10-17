// Durations as people read them, without wording: a clock face (`12:05`, `1:02:03`) and the
// unit parts of a written duration (43 min 12 s), which a page words through its own catalog.

/** How a clock face treats a partial second: a stopwatch rounds down, a countdown up. */
export type ClockRounding = 'down' | 'up';

/**
 * Milliseconds as a clock face: `m:ss`, or `h:mm:ss` from an hour. A negative or non-finite
 * duration reads as zero.
 */
export function clockText(ms: number, rounding: ClockRounding = 'down'): string {
  const span = Number.isFinite(ms) ? Math.max(0, ms) / 1000 : 0;
  const total = rounding === 'up' ? Math.ceil(span) : Math.floor(span);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = String(total % 60).padStart(2, '0');
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, '0')}:${seconds}`
    : `${minutes}:${seconds}`;
}

/** The units a written duration uses, largest first. */
export type DurationUnit = 'd' | 'h' | 'min' | 's' | 'ms';

/** One part of a written duration, such as 43 min. */
export interface DurationPart {
  unit: DurationUnit;
  value: number;
}

const UNITS: readonly [Exclude<DurationUnit, 'ms'>, number][] = [
  ['d', 86400],
  ['h', 3600],
  ['min', 60],
  ['s', 1],
];

const round = (value: number, digits: number) => {
  const scale = 10 ** digits;
  return Math.round(value * scale) / scale;
};

/**
 * A duration in seconds as the parts people read: under a second in milliseconds (one decimal),
 * under an hour down to tenths of a second, and an hour or more to the whole second, each with
 * its zero parts left out (43 min 12 s; 8 h 45 min 36 s; 864 ms). Zero is `0 s`. A negative or
 * non-finite duration (one that never ends) has no parts.
 */
export function durationParts(seconds: number): DurationPart[] {
  if (!Number.isFinite(seconds) || seconds < 0) return [];
  if (seconds === 0) return [{ unit: 's', value: 0 }];
  if (seconds < 1) {
    const ms = round(seconds * 1000, 1);
    if (ms < 1000) return [{ unit: 'ms', value: ms }];
  }
  let rest = seconds >= 3600 ? Math.round(seconds) : round(seconds, 1);
  const parts: DurationPart[] = [];
  for (const [unit, size] of UNITS) {
    const value = unit === 's' ? round(rest, 1) : Math.floor(rest / size + 1e-9);
    if (value > 0) parts.push({ unit, value });
    rest = round(rest - value * size, 1);
  }
  return parts.length > 0 ? parts : [{ unit: 's', value: 0 }];
}
