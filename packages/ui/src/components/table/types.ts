import type { ReactNode } from 'react';

export interface Column<T> {
  key: string;
  label: string;
  mono?: boolean;
  render?: (row: T) => ReactNode;
}

export interface TableProps<T> {
  columns: Column<T>[];
  rows: T[];
}
