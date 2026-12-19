import { type RefObject, useEffect, useRef, useState } from 'react';

/**
 * Follows an element's content width in whole CSS pixels, so a chart drawn in an SVG can use
 * real pixels and keep its text legible at any width. `initial` applies until the first
 * measurement (and where `ResizeObserver` is missing, as in a server render); a zero width (a
 * hidden element) keeps the last one.
 */
export function useElementWidth<T extends Element = HTMLDivElement>(
  initial: number,
): readonly [RefObject<T | null>, number] {
  const ref = useRef<T>(null);
  const [width, setWidth] = useState(initial);
  useEffect(() => {
    const element = ref.current;
    if (!element || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(([entry]) => {
      const next = Math.round(entry.contentRect.width);
      if (next > 0) setWidth(next);
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return [ref, width] as const;
}
