// Form primitives — Select / Switch, native and styled. The calendar controls are their own
// components (`date-picker`, `date-field`, `date-time-field`).
import { controlClass, useFieldControl } from '#ui/components/field/field-control';
import { Icon, Icons } from '#ui/components/icon';
import type { SelectProps, SwitchProps } from './types';

export function Select({ value, options, onChange, ariaLabel, disabled }: SelectProps) {
  const wiring = useFieldControl({});
  return (
    <div className="relative flex w-full items-center">
      <select
        {...wiring}
        aria-label={ariaLabel}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value)}
        className={`${controlClass} w-full appearance-none pr-8`}
      >
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label as string}
          </option>
        ))}
      </select>
      <span
        aria-hidden="true"
        className="pointer-events-none absolute right-2.5 inline-flex items-center text-fg-muted"
      >
        <Icon name={Icons.ChevronDown} size={15} />
      </span>
    </div>
  );
}

/**
 * One native button with the switch role: the track and the label are a single control, so a
 * click on either toggles it, Enter and Space toggle it natively, and the label names it.
 */
export function Switch({
  checked,
  onChange,
  label,
  disabled = false,
  loading = false,
}: SwitchProps) {
  const inactive = disabled || loading;
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-busy={loading || undefined}
      disabled={inactive}
      onClick={() => !inactive && onChange(!checked)}
      className="flex cursor-pointer select-none items-center gap-2 text-fg-muted text-fs-4 disabled:cursor-not-allowed disabled:opacity-50"
    >
      <span
        aria-hidden="true"
        className={`relative inline-flex h-5 w-9 flex-shrink-0 items-center rounded-full transition-colors ${checked ? 'bg-accent' : 'bg-[var(--border-strong)]'}`}
      >
        <span
          className={`inline-block h-4 w-4 transform rounded-full bg-white shadow transition-transform ${checked ? 'translate-x-[18px]' : 'translate-x-0.5'}`}
        />
      </span>
      <span>{label}</span>
    </button>
  );
}
