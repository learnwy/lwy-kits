// Form primitives — Select / Switch / DatePicker. Native controls, styled with tokens.
// DatePicker supports `workdayOnly` (snaps weekend picks back to Friday) for the canteen filter.
import type { DatePickerProps, SelectProps, SwitchProps } from './types';

const FIELD = 'rounded-[var(--radius-sm)] border border-border bg-panel px-2.5 py-1.5 text-[13px] text-fg';

export function Select({ value, options, onChange, ariaLabel }: SelectProps) {
  return (
    <select aria-label={ariaLabel} value={value} onChange={(e) => onChange(e.target.value)} className={FIELD}>
      {options.map((o) => (
        <option key={o.value} value={o.value}>{o.label as string}</option>
      ))}
    </select>
  );
}

export function Switch({ checked, onChange, label }: SwitchProps) {
  return (
    <label className="flex cursor-pointer select-none items-center gap-2 text-[13px] text-fg-muted">
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`relative h-[18px] w-8 rounded-full transition-colors ${checked ? 'bg-accent' : 'bg-[var(--border-strong)]'}`}
      >
        <span className={`absolute top-0.5 h-[14px] w-[14px] rounded-full bg-white transition-transform ${checked ? 'translate-x-[15px]' : 'translate-x-0.5'}`} />
      </button>
      {label}
    </label>
  );
}

export function DatePicker({ value, onChange, workdayOnly = false, ariaLabel }: DatePickerProps) {
  const handle = (v: string) => onChange(workdayOnly && v ? snapToWorkday(v) : v);
  return (
    <input
      type="date"
      aria-label={ariaLabel}
      title={workdayOnly ? '仅工作日（周末不供餐）' : undefined}
      value={value}
      onChange={(e) => handle(e.target.value)}
      className={FIELD}
    />
  );
}

/** If date (YYYY-MM-DD) is Sat/Sun, move back to Friday; else unchanged. Pure/testable. */
export function snapToWorkday(ymd: string): string {
  const d = new Date(ymd + 'T00:00:00');
  const day = d.getDay(); // 0 Sun … 6 Sat
  if (day === 6) d.setDate(d.getDate() - 1);
  else if (day === 0) d.setDate(d.getDate() - 2);
  return d.toISOString().slice(0, 10);
}
