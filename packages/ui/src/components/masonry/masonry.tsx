// Masonry — the ONLY place `masonic` is imported (wrapping rule). Responsive column count by
// container width + built-in virtualization (masonic only mounts visible cards). Pages pass
// items + a render function; column width/gutters are tunable with sane defaults.
//
// IMPORTANT: the rendered item must NOT set its own vertical margin — masonic measures the
// item's box height to position the next one, and margins (which can collapse) aren't counted,
// causing overlap. Use `rowGutter` for vertical spacing instead.
import { Masonry as Masonic } from 'masonic';
import type { MasonryProps } from './types';

export function Masonry<T>({ items, render, columnWidth = 300, columnGutter = 14, rowGutter = 14, itemKey }: MasonryProps<T>) {
  return (
    <Masonic
      items={items}
      columnWidth={columnWidth}
      columnGutter={columnGutter}
      rowGutter={rowGutter}
      itemKey={itemKey ? (data, index) => itemKey(data as T, index) : undefined}
      render={({ index, data }) => render(data as T, index)}
    />
  );
}
