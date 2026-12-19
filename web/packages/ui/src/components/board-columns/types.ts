import type { ReactNode } from 'react';

/** One column of a board: its heading, optional count and hint line, and its items. */
export interface BoardColumnSpec {
  /** Stable key of the column. */
  id: string;
  /** The heading; also the accessible name of the column's scroll region. */
  title: ReactNode;
  /** Shown beside the title, outside the accessible name (an item count). */
  count?: ReactNode;
  /** One line under the heading saying what the column holds. */
  description?: ReactNode;
  /** The column's items (or its empty state). */
  children: ReactNode;
}

export interface BoardColumnsProps {
  columns: readonly BoardColumnSpec[];
  /** Accessible name of the whole board (a region when set). */
  label?: string;
  /** The narrowest a column gets before the board scrolls sideways (wide) or wraps (narrow), in px. */
  minColumnWidth?: number;
  /** Space between columns, in px. */
  gap?: number;
}
