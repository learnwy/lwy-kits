// The kit's calendar popover, shared by DatePicker and DateField: react-day-picker (imported only
// here) in the page's language and week start, with a month and year dropdown, `min`/`max` and
// disabled days, today from the injected clock in the person's time zone, and no buttons for the
// neighbouring months' days. Civil `YYYY-MM-DD` days cross to the widget's local-midnight Dates
// through local components, never `toISOString`.
import {
  type FocusEvent,
  type KeyboardEvent,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { type DayButtonProps, DayPicker, type Labels, type Matcher } from 'react-day-picker';
import { format } from 'date-fns';
import { enUS, zhCN } from 'date-fns/locale';
import { civilDayIn, isCivilDay } from '@learnwy/presentation';
import { useClock } from '#ui/hooks/use-clock';
import { type CatalogLanguage, catalogLanguage, useI18n } from '#ui/hooks/use-i18n';
import { useLocaleSettings } from '#ui/hooks/use-locale-settings';
import 'react-day-picker/style.css';
import { datePickerMessages } from './date-picker.strings';
import type { CalendarBounds } from './types';

/** The calendar's month and weekday names for each catalog language. */
const calendarLocales: Readonly<Record<CatalogLanguage, typeof enUS>> = {
  en: enUS,
  'zh-Hans': zhCN,
};

/** How far the year dropdown reaches past today (and the value) when no bound is given. */
const OPEN_YEARS = 100;
/** The space kept between the popover and the viewport's edge. */
const EDGE_GAP_PX = 8;

/**
 * The open state of a calendar popover: outside clicks and Tab out close it, and Escape closes it
 * and puts focus back on the button that opened it.
 */
export function useCalendarPopover() {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!open) return;
    const onDocument = (event: MouseEvent) => {
      if (root.current && !root.current.contains(event.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', onDocument);
    return () => document.removeEventListener('mousedown', onDocument);
  }, [open]);

  const close = () => {
    setOpen(false);
    trigger.current?.focus();
  };
  return {
    open,
    root,
    trigger,
    close,
    toggle: () => setOpen((was) => !was),
    dismissOnEscape: (event: KeyboardEvent) => {
      if (open && event.key === 'Escape') {
        event.preventDefault();
        close();
      }
    },
    closeOnFocusOut: (event: FocusEvent) => {
      const next = event.relatedTarget as Node | null;
      if (!next || !root.current?.contains(next)) setOpen(false);
    },
  };
}

export interface CalendarPanelProps extends CalendarBounds {
  /** The selected day, `YYYY-MM-DD`, or empty; the calendar opens on its month. */
  value: string;
  onPick: (day: string) => void;
  /** The dialog's accessible name, or the ids that name it. */
  label?: string;
  labelledBy?: string;
  workdayOnly?: boolean;
  onKeyDown: (event: KeyboardEvent) => void;
  onBlur: (event: FocusEvent) => void;
}

/** The open calendar: a named dialog under its button, kept inside the viewport. */
export function CalendarPanel({
  value,
  onPick,
  label,
  labelledBy,
  min,
  max,
  disabledDays,
  workdayOnly = false,
  onKeyDown,
  onBlur,
}: CalendarPanelProps) {
  const { locale, t } = useI18n(datePickerMessages);
  const { weekStartDay, timeZone } = useLocaleSettings();
  const clock = useClock();
  const [today] = useState(() => civilDayIn(clock.now(), timeZone));
  const selected = isCivilDay(value) ? value : undefined;
  const anchor = clampDay(selected ?? today, min, max);
  const span = navigationSpan(selected ?? anchor, today, min, max);

  // Shift the panel left when it would cross the viewport's right edge (a field in the right
  // column of a narrow screen).
  const panel = useRef<HTMLDivElement>(null);
  const [shift, setShift] = useState(0);
  useLayoutEffect(() => {
    const box = panel.current?.getBoundingClientRect();
    const width = document.documentElement.clientWidth;
    if (!box || width === 0) return;
    const overflow = box.right - (width - EDGE_GAP_PX);
    if (overflow > 0) setShift(Math.min(overflow, Math.max(0, box.left - EDGE_GAP_PX)));
  }, []);

  const disabled: Matcher[] = [];
  if (min) disabled.push({ before: localDate(min) });
  if (max) disabled.push({ after: localDate(max) });
  if (workdayOnly) disabled.push({ dayOfWeek: [0, 6] });
  if (disabledDays) disabled.push((date: Date) => disabledDays(civilOf(date)));

  const calendarLocale = calendarLocales[catalogLanguage(locale)];
  const labels: Partial<Labels> = {
    labelNext: () => t('datePicker.calendar.next'),
    labelPrevious: () => t('datePicker.calendar.previous'),
    labelMonthDropdown: () => t('datePicker.calendar.month'),
    labelYearDropdown: () => t('datePicker.calendar.year'),
    labelDayButton: (date, modifiers) => {
      // The widget's own full date ("Saturday, October 31st, 2026"), which pages' tests name.
      let name = format(date, 'PPPP', { locale: calendarLocale });
      if (modifiers.today) name = t('datePicker.calendar.today', { date: name });
      if (modifiers.selected) name = t('datePicker.calendar.selected', { date: name });
      return name;
    },
  };

  return (
    <div
      ref={panel}
      role="dialog"
      aria-label={label}
      aria-labelledby={labelledBy}
      onKeyDown={onKeyDown}
      // Tabbing out of the calendar closes it, so no open popup is left behind focus.
      onBlur={onBlur}
      style={shift > 0 ? { transform: `translateX(-${shift}px)` } : undefined}
      className="lwy-calendar absolute left-0 top-full z-30 mt-1 rounded-[var(--radius)] border border-border bg-panel p-2 shadow-[var(--shadow)]"
    >
      <DayPicker
        locale={calendarLocale}
        mode="single"
        required
        selected={selected ? localDate(selected) : undefined}
        onSelect={(date: Date) => onPick(civilOf(date))}
        defaultMonth={localDate(anchor)}
        startMonth={localDate(span.start)}
        endMonth={localDate(span.end)}
        captionLayout="dropdown"
        today={localDate(today)}
        disabled={disabled.length > 0 ? disabled : undefined}
        weekStartsOn={weekStartDay}
        labels={labels}
        components={{ DayButton: MonthDayButton }}
        autoFocus
      />
    </div>
  );
}

/**
 * A day of the shown month; the neighbouring months' days (hidden cells) render no button, so
 * they are neither tabbable nor announced.
 */
function MonthDayButton({ day: _day, modifiers, ...button }: DayButtonProps) {
  const ref = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (modifiers.focused) ref.current?.focus();
  }, [modifiers.focused]);
  if (modifiers.hidden) return <span />;
  return <button ref={ref} {...button} type="button" />;
}

/** `day` moved into `min`–`max`. */
export function clampDay(day: string, min?: string, max?: string): string {
  if (min && day < min) return min;
  if (max && day > max) return max;
  return day;
}

/** The months the dropdown offers: the bounds, else a century either side of today and `day`. */
function navigationSpan(day: string, today: string, min?: string, max?: string) {
  const year = (civil: string) => Number(civil.slice(0, 4));
  const low = Math.max(1, Math.min(year(day), year(today)) - OPEN_YEARS);
  const high = Math.max(year(day), year(today)) + OPEN_YEARS;
  return {
    start: min ?? `${String(low).padStart(4, '0')}-01-01`,
    end: max ?? `${String(high).padStart(4, '0')}-12-31`,
  };
}

/** The local midnight of a civil day, as the calendar widget works in. */
function localDate(day: string): Date {
  const [year, month, date] = day.split('-').map(Number);
  const local = new Date(2000, 0, 1);
  // `setFullYear` rather than the constructor, which reads years 0–99 as 1900–1999.
  local.setFullYear(year, month - 1, date);
  return local;
}

/** `YYYY-MM-DD` from a local Date's components (no UTC shift). */
export function civilOf(date: Date): string {
  const pad = (value: number, width: number) => String(value).padStart(width, '0');
  return `${pad(date.getFullYear(), 4)}-${pad(date.getMonth() + 1, 2)}-${pad(date.getDate(), 2)}`;
}
