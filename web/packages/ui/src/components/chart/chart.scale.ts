// The value-to-position math behind `LineChart`'s axes: round ticks, decade ticks, and the
// mapping of a value to its share of an axis on a linear or logarithmic scale. Pure, so a page
// can reuse it for its own drawing.
import type { ChartAxis, ChartScale } from './types';

/** The smallest 1, 2, or 5 × 10^k at or above `value` (`value` > 0). */
export function niceCeiling(value: number): number {
  const power = 10 ** Math.floor(Math.log10(value));
  const step = [1, 2, 5, 10].find((multiple) => multiple * power >= value * (1 - 1e-12)) ?? 10;
  return step * power;
}

/** About `count` evenly spaced round ticks covering `min`…`max`, both ends included. */
export function linearTicks(min: number, max: number, count = 5): number[] {
  if (!(max > min)) return [min];
  const step = niceCeiling((max - min) / count);
  const ticks: number[] = [];
  const first = Math.ceil(min / step - 1e-9) * step;
  for (let value = first; value <= max + step * 1e-9; value += step)
    ticks.push(Number(value.toPrecision(12)));
  return ticks;
}

/** How {@link niceRange} rounds a value axis. */
export interface NiceRangeOptions {
  /** The step both ends snap to; unset, a round step that gives about `count` ticks. */
  step?: number;
  /** About how many ticks (5 by default). */
  count?: number;
  /** Whole steps of room added beyond each end (0 by default). */
  pad?: number;
  /** The lowest the axis may start, applied after the room (a weight never goes below 0). */
  floor?: number;
}

/**
 * A value axis over `values` (pass 0 or a range's ends among them to keep them in view), both
 * ends on a multiple of the step, at least one step tall, with `pad` steps of room and ticks
 * from {@link linearTicks}. A flat set of values spans at least 1 when the step is derived, and
 * no finite value at all is read as 0.
 */
export function niceRange(
  values: readonly number[],
  options: NiceRangeOptions = {},
): { min: number; max: number; ticks: number[] } {
  const { count = 5, pad = 0, floor = Number.NEGATIVE_INFINITY } = options;
  const finite = values.filter(Number.isFinite);
  if (finite.length === 0) finite.push(0);
  const low = Math.min(...finite);
  const high = Math.max(...finite);
  const step = options.step ?? niceCeiling(Math.max(high - low, 1) / count);
  const bottom = Math.floor(low / step) * step;
  const top = Math.max(bottom + step, Math.ceil(high / step) * step);
  const min = Math.max(floor, bottom - pad * step);
  const max = top + pad * step;
  return { min, max, ticks: linearTicks(min, max, count) };
}

/** Powers of ten from `min` to `max` (both powers of ten), at most about six of them. */
export function decadeTicks(min: number, max: number): number[] {
  const low = Math.round(Math.log10(min));
  const high = Math.round(Math.log10(max));
  const every = Math.max(1, Math.ceil((high - low) / 6));
  const ticks: number[] = [];
  for (let decade = low; decade <= high; decade += every) ticks.push(10 ** decade);
  return ticks;
}

/** One axis resolved against its data: its bounds, its ticks, and a value's share of it. */
export interface ResolvedAxis {
  min: number;
  max: number;
  ticks: number[];
  /**
   * A value's share of the axis, 0 at `min` and 1 at `max`, held within −0.05…1.05 so a value
   * far outside (or infinite) lands just past the edge, where the plot clips it. A value a log
   * axis cannot show (zero or negative) sits on its bottom edge.
   */
  share: (value: number) => number;
}

const hold = (share: number) => Math.min(1.05, Math.max(-0.05, share));

/**
 * The axis for `values` (the finite ones decide unset bounds). Linear: unset bounds are the data's
 * range, the lower one at most 0 and the upper one rounded up to a tick. Logarithmic: unset bounds
 * are the whole decades around the positive values.
 */
export function resolveAxis(axis: ChartAxis | undefined, values: readonly number[]): ResolvedAxis {
  const scale: ChartScale = axis?.scale ?? 'linear';
  const finite = values.filter(Number.isFinite);
  if (scale === 'log') {
    const positive = finite.filter((value) => value > 0);
    const min = axis?.min ?? 10 ** Math.floor(Math.log10(Math.min(1, ...positive)));
    const top = axis?.max ?? 10 ** Math.ceil(Math.log10(Math.max(min * 10, ...positive)));
    const max = top > min ? top : min * 10;
    const low = Math.log10(min);
    const span = Math.log10(max) - low;
    return {
      min,
      max,
      ticks: [...(axis?.ticks ?? decadeTicks(min, max))],
      share: (value) => (value > 0 ? hold((Math.log10(value) - low) / span) : 0),
    };
  }
  const min = axis?.min ?? Math.min(0, ...finite);
  let max = axis?.max;
  if (max === undefined) {
    const top = Math.max(min, ...finite);
    const step = niceCeiling(Math.max(top - min, 1e-9) / 5);
    max = Math.max(min + step, Math.ceil(top / step - 1e-9) * step);
  }
  const span = max - min || 1;
  return {
    min,
    max,
    ticks: [...(axis?.ticks ?? linearTicks(min, max))],
    share: (value) => (Number.isNaN(value) ? 0 : hold((value - min) / span)),
  };
}
