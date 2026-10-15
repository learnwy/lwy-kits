import type { ReactNode } from 'react';

export interface Column<T> {
  key: string;
  label: string;
  mono?: boolean;
  render?: (row: T) => ReactNode;
  /** A tooltip for the cell, e.g. the full text of a truncated value. */
  cellTitle?: (row: T) => string | undefined;
  /** Marks the cell with the warning tint, e.g. a field a row lacks. */
  cellTone?: (row: T) => 'warn' | undefined;
}

export interface TableProps<T> {
  columns: Column<T>[];
  rows: T[];
  /** The table's accessible name, when no visible heading names it. */
  label?: string;
  /** A leading column that numbers the rows from 1, as row headers. */
  rowNumbers?: boolean;
  /**
   * Scrolls the table inside a bordered box of at most this height (a CSS length), keeping the
   * header row and the row-number column in view. Without it the table scrolls sideways only.
   */
  maxHeight?: string;
  /** Tighter cells with no wrapping, for wide text data. */
  compact?: boolean;
}
