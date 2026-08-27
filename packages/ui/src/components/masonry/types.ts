import type { ReactNode } from 'react';

export interface MasonryProps<T> {
  items: T[];
  render: (item: T, index: number) => ReactNode;
  /** target column width in px; drives the responsive column count. */
  columnWidth?: number;
  columnGutter?: number;
  rowGutter?: number;
  /** stable key per item (falls back to index). */
  itemKey?: (item: T, index: number) => string | number;
}
