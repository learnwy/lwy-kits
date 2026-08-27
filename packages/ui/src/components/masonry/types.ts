import type { ReactNode } from 'react';

export interface MasonryProps<T> {
  items: T[];
  render: (item: T, index: number) => ReactNode;
  /** target column width in px; masonic derives column count from container width. */
  columnWidth?: number;
  columnGutter?: number;
  rowGutter?: number;
  /** stable key per item (falls back to index). */
  itemKey?: (item: T, index: number) => string | number;
}
