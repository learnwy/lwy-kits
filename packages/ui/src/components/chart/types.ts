import type { ReactNode } from 'react';

/** One line of a `LineChart`. */
export interface Series {
  /** The values, in x order. */
  points: readonly number[];
  /** Each point's x value; unset, its index. */
  x?: readonly number[];
  /** A CSS colour, normally a token (`var(--info)`); unset, the accent. */
  color?: string;
  /** An SVG `stroke-dasharray` (`'8 4'`), so lines differ by more than colour. */
  dash?: string;
  /** The line's name in the legend. */
  label?: string;
  /** A stable id, set as the line's and its legend entry's `data-series`. */
  id?: string;
}

/** How an axis maps values: evenly, or by powers of ten. */
export type ChartScale = 'linear' | 'log';

/** One axis of a `LineChart`; any axis turns on the drawn-to-scale mode. */
export interface ChartAxis {
  /** The axis caption: under the x axis, above the y axis. */
  label?: string;
  /** The value at the axis's start; unset, from the data (0 or below on a linear axis). */
  min?: number;
  /** The value at its end; unset, from the data, rounded up to a tick. */
  max?: number;
  /** `linear` by default. */
  scale?: ChartScale;
  /** The tick values; unset, round values (linear) or powers of ten (log). */
  ticks?: readonly number[];
  /** Each tick's text; unset, the number in the page's locale. */
  format?: (value: number) => string;
}

/** A point called out on the plot, such as the current operating point. */
export interface ChartMarker {
  x: number;
  y: number;
  /** Its accessible name and tooltip. */
  label: string;
  /** A CSS colour; unset, the critical tone. */
  color?: string;
}

/** The design tone of a `ChartBand`: its fill is the tone's soft token, its edge the tone. */
export type ChartBandTone = 'ok' | 'warn' | 'crit' | 'info' | 'muted';

/**
 * A horizontal range of values shaded behind the lines, such as a healthy range or a tariff's
 * tier. `from`/`to` are values on the y axis in either order; an open end is `-Infinity` or
 * `Infinity` and reaches the plot's edge. Finite ends count toward an unset y axis's bounds.
 */
export interface ChartBand {
  from: number;
  to: number;
  /** `muted` by default. */
  tone?: ChartBandTone;
  /** Its name in the legend, its tooltip, and the chart's accessible description. */
  label: string;
  /** A stable id, set as the band's and its legend entry's `data-band`. */
  id?: string;
}

/**
 * A line chart. With no axis and no marker it is a sparkline stretched to its container (`width`
 * and `height` are its view box). With an axis or a marker it is drawn to scale: it follows its
 * container's width in real pixels, `height` is its height in pixels, and ticks, captions, and
 * markers are placed on the plot, which clips lines that leave it. Bands also draw it to scale.
 */
export interface LineChartProps {
  series: Series[];
  width?: number;
  height?: number;
  pad?: number;
  xAxis?: ChartAxis;
  yAxis?: ChartAxis;
  markers?: readonly ChartMarker[];
  /**
   * Value ranges shaded across the plot behind the lines, in the legend after the series, and
   * named in the chart's accessible description with their bounds in the y axis's format.
   */
  bands?: readonly ChartBand[];
  /** Shows each labelled series (then each band) with its colour and dash pattern under the chart. */
  legend?: boolean;
  /** Fills the area under the first series; on by default. */
  area?: boolean;
  /** The chart's accessible name (the drawing is one image). */
  label?: string;
}

/** One column of a `BarChart`: a time bucket or category, oldest or first on the left. */
export interface ChartBar {
  /** A stable identity, e.g. the bucket's start time. */
  key: string | number;
  /** Absent for a bucket without samples, drawn as a gap (distinct from zero). */
  value?: number;
  /** The bar's accessible name and tooltip, e.g. "10:00: 12 ms" (the caller formats it). */
  label: string;
}

export interface BarChartProps {
  /** The caption's leading text. */
  title: ReactNode;
  bars: ChartBar[];
  /** The caption's trailing text, e.g. the formatted peak or "no samples". */
  summary?: ReactNode;
  /** Text under the first and the last bar, e.g. their times. */
  startLabel?: ReactNode;
  endLabel?: ReactNode;
}

/** A short sample of a series' line, for a legend or a list that names the series. */
export interface SeriesSwatchProps {
  color?: string;
  dash?: string;
}

export interface BarRowProps {
  label: string;
  pct: number;
  value: React.ReactNode;
}
