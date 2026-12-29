import { useId, useRef, type KeyboardEvent } from 'react';
import type { TabsProps } from './types';

function resolveNextTabIndex(key: string, current: number, last: number): number | null {
  if (key === 'ArrowRight') return current === last ? 0 : current + 1;
  if (key === 'ArrowLeft') return current <= 0 ? last : current - 1;
  if (key === 'Home') return 0;
  if (key === 'End') return last;
  return null;
}

/**
 * A tab list and the selected tab's panel (WAI-ARIA tabs with automatic activation): arrow keys
 * move between tabs and select them, Home and End jump to the ends, and only the selected tab
 * is in the tab order. The owner keeps the selection, so it can live in the URL.
 */
export function Tabs<T extends string>({
  label,
  items,
  active,
  onSelect,
  children,
  panelClassName = '',
  listClassName,
}: TabsProps<T>) {
  const base = useId();
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const tabId = (id: T) => `${base}-tab-${id}`;
  const panelId = `${base}-panel`;

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const current = items.findIndex((item) => item.id === active);
    const next = resolveNextTabIndex(event.key, current, items.length - 1);
    if (next === null || next === current) return;
    event.preventDefault();
    onSelect(items[next].id);
    buttons.current[next]?.focus();
  }

  return (
    <>
      <div
        role="tablist"
        aria-label={label}
        onKeyDown={onKeyDown}
        className={`relative mb-4 flex min-w-0 shrink-0 flex-wrap gap-1 overscroll-none border-b border-border${listClassName ? ` ${listClassName}` : ''}`}
      >
        {items.map((item, index) => {
          const selected = item.id === active;
          return (
            <button
              key={item.id}
              ref={(element) => {
                buttons.current[index] = element;
              }}
              type="button"
              role="tab"
              id={tabId(item.id)}
              aria-selected={selected}
              aria-controls={panelId}
              tabIndex={selected ? 0 : -1}
              onClick={() => onSelect(item.id)}
              className={`-mb-px shrink-0 cursor-pointer border-b-2 px-3 py-2 text-sm font-medium ${selected ? 'border-[var(--accent)] text-[var(--accent)]' : 'border-transparent text-fg-dim hover:text-fg'}`}
            >
              {item.label}
            </button>
          );
        })}
      </div>
      <div role="tabpanel" id={panelId} aria-labelledby={tabId(active)} className={panelClassName}>
        {children}
      </div>
    </>
  );
}
