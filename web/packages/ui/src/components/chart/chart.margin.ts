// The room an axis's tick labels take beside the plot. Estimated from the label text rather than
// measured in the rendered font, so it is the same in every browser, on the server, and in a
// jsdom test, and a chart is laid out in one pass.
import { displayWidth } from '@learnwy/presentation';

/** The tick text's size in pixels: `text-fs-2`, the design tokens' `fs-2` step (11 px). */
const TICK_FONT_PX = 11;

/**
 * One column of tick text in pixels. Tabular digits are about 0.6 em; Latin capitals and currency
 * signs (`CN¥`, `K`, `M`) run a little wider, so a column is 0.65 em. A wide East Asian character
 * (the zh-CN compact unit for ten thousand) counts as two columns.
 */
const TICK_COLUMN_PX = TICK_FONT_PX * 0.65;

/** The gap between a value tick's text and the plot's left edge. */
export const TICK_GAP_PX = 6;

/** Room kept between the widest label and the chart's own left edge. */
const EDGE_PX = 4;

/** The narrowest value-axis margin, for one-digit ticks. */
const MIN_AXIS_MARGIN_PX = 28;

/** The widest value-axis margin as a share of the chart's width, so the plot keeps most of it. */
const MAX_AXIS_SHARE = 0.4;

/**
 * The left margin that fits the widest of `labels` (the value axis's formatted ticks) in a chart
 * `width` pixels wide: its display width at the tick font, the gap to the plot, and a small edge,
 * at least 28 px and at most 40% of the width (`CN¥500K` takes 61 px).
 */
export function valueAxisMargin(labels: readonly string[], width: number): number {
  const widest = Math.max(0, ...labels.map(displayWidth));
  const fit = Math.ceil(widest * TICK_COLUMN_PX) + TICK_GAP_PX + EDGE_PX;
  const most = Math.max(MIN_AXIS_MARGIN_PX, Math.floor(width * MAX_AXIS_SHARE));
  return Math.min(most, Math.max(MIN_AXIS_MARGIN_PX, fit));
}
