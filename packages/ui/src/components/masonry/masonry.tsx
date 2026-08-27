// Masonry — the ONLY place `masonic` is imported (wrapping rule). Responsive column count by
// container width + built-in virtualization (masonic only mounts visible cards). Pages pass
// items + a render function; column width/gutter are tunable with sane defaults.
import { Masonry as Masonic } from 'masonic';
import type { MasonryProps } from './types';

export function Masonry<T>({ items, render, columnWidth = 300, columnGutter = 14, itemKey }: MasonryProps<T>) {
  return (
    <Masonic
      items={items}
      columnWidth={columnWidth}
      columnGutter={columnGutter}
      itemKey={itemKey ? (data, index) => itemKey(data as T, index) : undefined}
      render={({ index, data }) => <>{render(data as T, index)}</>}
    />
  );
}
