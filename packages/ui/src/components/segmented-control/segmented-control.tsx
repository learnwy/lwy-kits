import { useRef, type KeyboardEvent, type ReactNode } from 'react';

/** One selectable segment in {@link SegmentedControl}. */
export interface SegmentOption<T extends string = string> {
  /** Stable segment value. */
  id: T;
  /** Visible segment label. */
  label: ReactNode;
  /** Optional count badge shown after the label. */
  count?: ReactNode;
  /** Whether this segment is disabled. */
  disabled?: boolean;
}

/** Props for {@link SegmentedControl}. */
export interface SegmentedControlProps<T extends string = string> {
  /** Accessible group label (`aria-label`). */
  label: string;
  /** Ordered segment choices. */
  options: readonly SegmentOption<T>[];
  /** Currently active segment id. */
  value: T;
  /** Invoked when the user selects another segment by click or keyboard arrows. */
  onChange: (value: T) => void;
  /** Visual density (`sm` for inline toolbar filters, `md` for primary mode toggles). */
  size?: 'sm' | 'md';
  /** Optional extra classes on the outer pill track. */
  className?: string;
  /** Optional extra classes on each segment button. */
  itemClassName?: string;
}

/**
 * Accessible pill-track segmented filter/mode switch (`role="radiogroup"`) with roving `tabIndex`
 * and Left/Right/Home/End keyboard navigation. Replaces ad-hoc `role="tablist"` button rows that
 * have no tabpanels or keyboard arrow handling.
 */
export function SegmentedControl<T extends string>({
  label,
  options,
  value,
  onChange,
  size = 'sm',
  className = '',
  itemClassName = '',
}: SegmentedControlProps<T>) {
  const refs = useRef<(HTMLButtonElement | null)[]>([]);

  function moveFocus(fromIndex: number, step: 1 | -1 | 'first' | 'last') {
    const enabled = options
      .map((opt, idx) => ({ opt, idx }))
      .filter((entry) => !entry.opt.disabled);
    if (enabled.length === 0) return;
    let target = enabled[0];
    if (step === 'last') {
      target = enabled[enabled.length - 1];
    } else if (step !== 'first') {
      const pos = enabled.findIndex((entry) => entry.idx === fromIndex);
      const nextPos = pos < 0 ? 0 : (pos + step + enabled.length) % enabled.length;
      target = enabled[nextPos];
    }
    onChange(target.opt.id);
    refs.current[target.idx]?.focus();
  }

  function onKeyDown(event: KeyboardEvent<HTMLFieldSetElement>) {
    const current = options.findIndex((opt) => opt.id === value);
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
      event.preventDefault();
      moveFocus(current, 1);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
      event.preventDefault();
      moveFocus(current, -1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      moveFocus(current, 'first');
    } else if (event.key === 'End') {
      event.preventDefault();
      moveFocus(current, 'last');
    }
  }

  const pad = size === 'md' ? 'px-3.5 py-1.5 text-fs-4' : 'px-2.5 py-1 text-fs-3';

  return (
    <fieldset
      aria-label={label}
      onKeyDown={onKeyDown}
      className={`m-0 inline-flex flex-wrap items-center gap-0.5 rounded-[var(--radius-pill)] border border-border bg-panel-2 p-0.5${className ? ` ${className}` : ''}`}
    >
      {options.map((option, index) => {
        const active = option.id === value;
        return (
          <button
            key={option.id}
            ref={(el) => {
              refs.current[index] = el;
            }}
            type="button"
            aria-pressed={active}
            data-active={active}
            disabled={option.disabled}
            tabIndex={active ? 0 : -1}
            onClick={() => !option.disabled && onChange(option.id)}
            className={`inline-flex cursor-pointer items-center gap-1.5 rounded-[var(--radius-pill)] font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-50 ${pad} ${active ? 'bg-panel text-fg shadow-[var(--shadow)]' : 'text-fg-muted hover:text-fg'}${itemClassName ? ` ${itemClassName}` : ''}`}
          >
            <span>{option.label}</span>
            {option.count != null && (
              <span className="rounded-[var(--radius-pill)] bg-panel-2 px-1.5 py-0.5 text-fg-dim text-fs-1">
                {option.count}
              </span>
            )}
          </button>
        );
      })}
    </fieldset>
  );
}
