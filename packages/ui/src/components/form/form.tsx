// Form primitives — Select / Switch / DatePicker. Select/Switch are native+styled; DatePicker
// wraps react-day-picker (the ONLY place it's imported) as a popover calendar. `workdayOnly`
// disables weekends. Timezone-safe date <-> string via local Y/M/D (never toISOString).
import { type KeyboardEvent, useEffect, useRef, useState } from 'react';
import { DayPicker } from 'react-day-picker';
import { enUS, zhCN } from 'date-fns/locale';
import { type CatalogLanguage, catalogLanguage, useI18n } from '#ui/hooks/use-i18n';
import { useLocaleSettings } from '#ui/hooks/use-locale-settings';
import { controlClass, useFieldControl } from '#ui/components/field/field-control';
import 'react-day-picker/style.css';
import { formMessages } from './form.strings';
import type { DatePickerProps, SelectProps, SwitchProps } from './types';

/** The calendar's month and weekday names for each catalog language. */
const calendarLocales: Readonly<Record<CatalogLanguage, typeof enUS>> = {
  en: enUS,
  'zh-Hans': zhCN,
};

export function Select({ value, options, onChange, ariaLabel, disabled }: SelectProps) {
  const wiring = useFieldControl({});
  return (
    <select
      {...wiring}
      aria-label={ariaLabel}
      value={value}
      disabled={disabled}
      onChange={(e) => onChange(e.target.value)}
      className={controlClass}
    >
      {options.map((o) => (
        <option key={o.value} value={o.value}>
          {o.label as string}
        </option>
      ))}
    </select>
  );
}

/**
 * One native button with the switch role: the track and the label are a single control, so a
 * click on either toggles it, Enter and Space toggle it natively, and the label names it.
 */
export function Switch({ checked, onChange, label }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className="flex cursor-pointer select-none items-center gap-2 text-fs-4 text-fg-muted"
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

export function DatePicker({ value, onChange, workdayOnly = false, ariaLabel }: DatePickerProps) {
  const { locale, t } = useI18n(formMessages);
  const { weekStartDay } = useLocaleSettings();
  // A button has no `required`; the Field's marker still shows it.
  const { required: _required, ...wiring } = useFieldControl({});
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const selected = value ? parseLocal(value) : undefined;

  // close on outside click
  useEffect(() => {
    if (!open) return;
    const onDoc = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', onDoc);
    return () => document.removeEventListener('mousedown', onDoc);
  }, [open]);

  const close = () => {
    setOpen(false);
    trigger.current?.focus();
  };

  const pick = (d: Date | undefined) => {
    if (!d) return;
    let out = fmtLocal(d);
    if (workdayOnly) out = snapToWorkday(out);
    onChange(out);
    close();
  };

  const dismissOnEscape = (e: KeyboardEvent) => {
    if (open && e.key === 'Escape') {
      e.preventDefault();
      close();
    }
  };

  return (
    <div ref={ref} className="relative inline-block">
      <button
        {...wiring}
        ref={trigger}
        type="button"
        aria-label={ariaLabel}
        aria-haspopup="dialog"
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        onKeyDown={dismissOnEscape}
        className={`${controlClass} inline-flex items-center gap-2`}
        title={workdayOnly ? t('Weekdays only') : undefined}
      >
        <span className="tabular-nums">{value || t('Choose a date')}</span>
        <span className="text-fg-dim" aria-hidden="true">
          ▾
        </span>
      </button>
      {open && (
        <div
          role="dialog"
          aria-label={ariaLabel}
          onKeyDown={dismissOnEscape}
          // Tabbing out of the calendar closes it, so no open popup is left behind focus.
          onBlur={(e) => {
            const next = e.relatedTarget as Node | null;
            if (!next || !ref.current?.contains(next)) setOpen(false);
          }}
          className="absolute z-30 mt-1 rounded-[var(--radius)] border border-border bg-panel p-2 shadow-[var(--shadow)]"
        >
          <DayPicker
            locale={calendarLocales[catalogLanguage(locale)]}
            mode="single"
            selected={selected}
            defaultMonth={selected}
            onSelect={pick}
            disabled={workdayOnly ? { dayOfWeek: [0, 6] } : undefined}
            weekStartsOn={weekStartDay}
            autoFocus
          />
        </div>
      )}
    </div>
  );
}

// The calendar widget works in local calendar dates, so these three convert between its Dates and
// the picker's YYYY-MM-DD value through local components. They are the DatePicker's own: a page's
// "today" comes from `civilDayIn(clock.now(), useLocaleSettings().timeZone)` (@learnwy/presentation),
// never from `new Date(now)` in the machine's zone.

/** Parse YYYY-MM-DD to a local Date (midnight local; no UTC shift). */
function parseLocal(ymd: string): Date {
  const [y, m, d] = ymd.split('-').map(Number);
  return new Date(y, m - 1, d);
}

/** If date (YYYY-MM-DD) is Sat/Sun, move back to Friday; else unchanged. Never toISOString
 * (which would shift the date across the UTC boundary in non-UTC zones). */
function snapToWorkday(ymd: string): string {
  const [y, m, d] = ymd.split('-').map(Number);
  const date = new Date(y, m - 1, d); // local midnight
  const day = date.getDay(); // 0 Sun … 6 Sat
  if (day === 6) date.setDate(date.getDate() - 1);
  else if (day === 0) date.setDate(date.getDate() - 2);
  return fmtLocal(date);
}

/** YYYY-MM-DD from local date components (no UTC shift). */
function fmtLocal(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}
