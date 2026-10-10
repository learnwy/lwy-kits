// Masonry — responsive CSS-columns masonry. Column count derives from container width
// (columnWidth as the target), cards flow into columns with no JS height measurement — so
// variable-height content can't overlap or crash (masonic's failure mode with dynamic cards).
// Same API as before (items/render/columnWidth/columnGutter/rowGutter/itemKey) so callers are
// unchanged. break-inside:avoid keeps each card whole within a column.
import { useEffect, useRef, useState } from 'react';
import type { MasonryProps } from './types';

export function Masonry<T>({
  items,
  render,
  columnWidth = 300,
  columnGutter = 14,
  rowGutter = 14,
  itemKey,
}: MasonryProps<T>) {
  const ref = useRef<HTMLDivElement>(null);
  const [cols, setCols] = useState(1);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const recompute = () => {
      const w = el.clientWidth;
      // target column count so each column is ~columnWidth, accounting for gutters; min 1.
      const n = Math.max(1, Math.floor((w + columnGutter) / (columnWidth + columnGutter)));
      setCols(n);
    };
    recompute();
    const ro = new ResizeObserver(recompute);
    ro.observe(el);
    return () => ro.disconnect();
  }, [columnWidth, columnGutter]);

  return (
    <div
      ref={ref}
      style={{
        columnCount: cols,
        columnGap: `${columnGutter}px`,
      }}
    >
      {items.map((item, i) => (
        <div
          key={itemKey ? itemKey(item, i) : i}
          style={{ breakInside: 'avoid', marginBottom: `${rowGutter}px` }}
        >
          {render(item, i)}
        </div>
      ))}
    </div>
  );
}
