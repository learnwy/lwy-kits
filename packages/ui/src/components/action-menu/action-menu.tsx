import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { Icon, Icons, type IconName } from '#ui/components/icon';

/** One selectable item inside {@link ActionMenu}. */
export interface ActionMenuItem {
  /** Stable item identifier. */
  id: string;
  /** Visible item label. */
  label: ReactNode;
  /** Invoked when the item is activated. */
  onSelect: () => void;
  /** Optional destructive styling (`danger`). */
  tone?: 'default' | 'danger';
  /** Disables this menu item. */
  disabled?: boolean;
}

/** Props for {@link ActionMenu}. */
export interface ActionMenuProps {
  /** Accessible label for the trigger button (`aria-label`). */
  label: string;
  /** Ordered menu actions. */
  items: readonly ActionMenuItem[];
  /** Optional trigger icon (`Icons.More` by default). */
  icon?: IconName;
  /** Disables opening the menu. */
  disabled?: boolean;
  /** Optional extra class on the wrapper. */
  className?: string;
}

/**
 * Accessible popover menu (`aria-haspopup="menu"`, `role="menu"`, `role="menuitem"`) with
 * ArrowUp/ArrowDown/Home/End focus navigation, Escape dismissal, and outside-click dismissal.
 */
export function ActionMenu({
  label,
  items,
  icon = Icons.More,
  disabled = false,
  className = '',
}: ActionMenuProps) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const itemRefs = useRef<(HTMLButtonElement | null)[]>([]);

  useEffect(() => {
    if (!open) return;
    const firstEnabled = items.findIndex((item) => !item.disabled);
    if (firstEnabled >= 0) itemRefs.current[firstEnabled]?.focus();
    function onPointerDown(event: MouseEvent) {
      if (rootRef.current && !rootRef.current.contains(event.target as Node)) {
        setOpen(false);
      }
    }
    function onKey(event: globalThis.KeyboardEvent) {
      if (event.key === 'Escape') {
        setOpen(false);
        triggerRef.current?.focus();
      }
    }
    document.addEventListener('mousedown', onPointerDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onPointerDown);
      document.removeEventListener('keydown', onKey);
    };
  }, [open, items]);

  function onMenuKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const enabled = items
      .map((item, idx) => ({ item, idx }))
      .filter((entry) => !entry.item.disabled);
    if (enabled.length === 0) return;
    const activeEl = document.activeElement;
    const currentPos = enabled.findIndex((entry) => itemRefs.current[entry.idx] === activeEl);
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      const next = enabled[(currentPos + 1) % enabled.length];
      itemRefs.current[next.idx]?.focus();
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      const prev = enabled[(currentPos - 1 + enabled.length) % enabled.length];
      itemRefs.current[prev.idx]?.focus();
    } else if (event.key === 'Home') {
      event.preventDefault();
      itemRefs.current[enabled[0].idx]?.focus();
    } else if (event.key === 'End') {
      event.preventDefault();
      itemRefs.current[enabled[enabled.length - 1].idx]?.focus();
    }
  }

  return (
    <div ref={rootRef} className={`relative inline-flex${className ? ` ${className}` : ''}`}>
      <button
        ref={triggerRef}
        type="button"
        aria-label={label}
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={disabled}
        onClick={() => setOpen((prev) => !prev)}
        className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-[var(--radius)] text-fg-muted transition-colors hover:bg-panel-2 hover:text-fg disabled:cursor-not-allowed disabled:opacity-50"
      >
        <Icon name={icon} size={18} />
      </button>
      {open && (
        <div
          role="menu"
          onKeyDown={onMenuKeyDown}
          className="absolute top-full right-0 z-30 mt-1 flex min-w-40 flex-col rounded-[var(--radius)] border border-border bg-panel p-1 shadow-[var(--shadow-popover)]"
        >
          {items.map((item, index) => (
            <button
              key={item.id}
              ref={(el) => {
                itemRefs.current[index] = el;
              }}
              type="button"
              role="menuitem"
              disabled={item.disabled}
              onClick={() => {
                if (item.disabled) return;
                setOpen(false);
                item.onSelect();
              }}
              className={`flex w-full cursor-pointer items-center rounded-[var(--radius-sm)] px-3 py-1.5 text-left font-medium text-fs-3 transition-colors hover:bg-panel-2 disabled:cursor-not-allowed disabled:opacity-50 ${item.tone === 'danger' ? 'text-crit' : 'text-fg'}`}
            >
              {item.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
