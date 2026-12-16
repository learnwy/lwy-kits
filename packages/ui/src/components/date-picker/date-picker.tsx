// DatePicker — a button showing the picked day that opens the kit's calendar popover. `min`,
// `max`, `disabledDays`, and `workdayOnly` (no Saturdays or Sundays) limit what can be picked;
// the calendar opens on the picked month, else on today's moved into `min`–`max`.
import { useContext } from 'react';
import { controlClass, FieldContext, useFieldControl } from '#ui/components/field/field-control';
import { useI18n } from '#ui/hooks/use-i18n';
import { CalendarPanel, useCalendarPopover } from './date-picker.calendar';
import { datePickerMessages } from './date-picker.strings';
import type { DatePickerProps } from './types';

/**
 * A click-only date: a button showing the picked day that opens the calendar. A date the reader
 * may also type is a `DateField`.
 *
 * @example
 * ```tsx
 * <DatePicker ariaLabel={t('Date')} value={day} onChange={setDay} workdayOnly max={lastMenuDay} />
 * ```
 */
export function DatePicker({
  value,
  onChange,
  workdayOnly = false,
  ariaLabel,
  min,
  max,
  disabledDays,
  disabled = false,
}: DatePickerProps) {
  const { t } = useI18n(datePickerMessages);
  // A button has no `required`; the Field's marker still shows it.
  const { required: _required, ...wiring } = useFieldControl({});
  const field = useContext(FieldContext);
  const popover = useCalendarPopover();

  const pick = (day: string) => {
    onChange(workdayOnly ? snapToWorkday(day) : day);
    popover.close();
  };

  return (
    <div ref={popover.root} className="relative inline-block">
      <button
        {...wiring}
        ref={popover.trigger}
        type="button"
        aria-label={ariaLabel}
        aria-haspopup="dialog"
        aria-expanded={popover.open}
        disabled={disabled}
        onClick={popover.toggle}
        onKeyDown={popover.dismissOnEscape}
        className={`${controlClass} inline-flex items-center gap-2`}
        title={workdayOnly ? t('datePicker.date.weekdaysOnly') : undefined}
      >
        <span className="tabular-nums">{value || t('datePicker.date.choose')}</span>
        <span className="text-fg-dim" aria-hidden="true">
          ▾
        </span>
      </button>
      {popover.open && (
        <CalendarPanel
          value={value}
          onPick={pick}
          label={ariaLabel}
          labelledBy={ariaLabel ? undefined : field?.labelId}
          min={min}
          max={max}
          disabledDays={disabledDays}
          workdayOnly={workdayOnly}
          onKeyDown={popover.dismissOnEscape}
          onBlur={popover.closeOnFocusOut}
        />
      )}
    </div>
  );
}

/** If `day` (YYYY-MM-DD) is a Saturday or Sunday, the Friday before; else `day` unchanged. */
function snapToWorkday(day: string): string {
  const [y, m, d] = day.split('-').map(Number);
  const date = new Date(y, m - 1, d); // local midnight
  const weekday = date.getDay(); // 0 Sun … 6 Sat
  if (weekday === 6) date.setDate(date.getDate() - 1);
  else if (weekday === 0) date.setDate(date.getDate() - 2);
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}
