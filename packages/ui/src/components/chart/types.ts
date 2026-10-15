import type { ReactNode } from 'react';

export interface Series {
  points: number[];
  color?: string;
}

export interface LineChartProps {
  series: Series[];
  width?: number;
  height?: number;
  pad?: number;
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

export interface BarRowProps {
  label: string;
  pct: number;
  value: React.ReactNode;
}
