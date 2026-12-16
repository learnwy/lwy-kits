// DateField — one labelled civil-date control: typed text plus the kit's calendar. Digits format
// as `YYYY-MM-DD` while typed (caret kept), other ways of writing a date (`1990/1/20`,
// `20.01.1990`, `01/20/1990` in the region's order, the Chinese style, full-width digits) are
// read and echoed ("Read as …"), and on leaving the field an unambiguous reading is rewritten as
// `YYYY-MM-DD`. A reading that took the reader's day/month order stays as typed, naming the order.
import { useContext, useId, useState } from 'react';
import { Field } from '#ui/components/field';
import { FieldContext } from '#ui/components/field/field-control';
import { useI18n } from '#ui/hooks/use-i18n';
import { useLocaleSettings } from '#ui/hooks/use-locale-settings';
import { type DateEntryReading, readDateEntry, readerDateOrder } from '#ui/time';
import {
  DateEntryControl,
  describeDate,
  useControlledDraft,
  useReportOnBoundsChange,
} from './date-field.entry';
import { dateFieldMessages } from './date-field.strings';
import type { DateFieldProps } from './types';

/**
 * A civil date the reader types (in whatever way they write dates) or picks from a calendar.
 * `onChange` hears `YYYY-MM-DD` once the text names an acceptable date and `''` otherwise.
 *
 * @example
 * ```tsx
 * <DateField label={t('Birth date')} value={birth} onChange={setBirth} min="1900-01-01" max={today} required />
 * // or as the control of a Field that also carries the page's own error:
 * <Field label={t('Start')} error={startError}>
 *   <DateField value={start} onChange={setStart} />
 * </Field>
 * ```
 */
export function DateField({
  value,
  onChange,
  label,
  hint,
  error,
  ariaLabel,
  pickerLabel,
  min,
  max,
  disabledDays,
  required: ownRequired,
  disabled,
  autoComplete,
  id,
  invalid,
  'aria-describedby': ownDescribedBy,
}: DateFieldProps) {
  const { t, locale } = useI18n(dateFieldMessages);
  const { region } = useLocaleSettings();
  const field = useContext(FieldContext);
  const order = readerDateOrder(region, locale);
  const read = (text: string) => readDateEntry(text, { order, min, max });
  const meaning = (reading: DateEntryReading) =>
    reading.kind === 'date' && !disabledDays?.(reading.value) ? reading.value : '';
  const [text, setText] = useControlledDraft(
    value,
    (next) => next,
    (draft) => meaning(read(draft)),
  );
  const [focused, setFocused] = useState(false);
  const [left, setLeft] = useState(false);
  const messageId = useId();

  const reading = read(text);
  const reportedByEdit = useReportOnBoundsChange(meaning(reading), value, onChange);
  const commit = (next: string) => {
    setText(next);
    const reported = meaning(read(next));
    reportedByEdit(reported);
    if (reported !== value) onChange(reported);
  };
  const leave = () => {
    setFocused(false);
    setLeft(true);
    if (reading.kind === 'date' && !reading.canonical && reading.assumed === undefined) {
      setText(reading.value);
    }
  };

  const required = Boolean(ownRequired || field?.required);
  const unavailable = reading.kind === 'date' && Boolean(disabledDays?.(reading.value));
  const own = describeDate(reading, { focused, unavailable }, t, locale);
  const missing = required && left && !focused && reading.kind === 'empty';
  const shownError = own.error ?? (missing ? t('dateField.required') : undefined) ?? error;
  const note = own.note ?? hint;
  const picked = reading.kind === 'date' || reading.kind === 'out-of-range' ? reading.value : '';

  const control = (inField: boolean) => (
    <DateEntryControl
      text={text}
      onText={commit}
      onPick={commit}
      onFocus={() => setFocused(true)}
      onBlur={leave}
      picked={picked}
      invalid={inField ? Boolean(invalid) : Boolean(invalid || shownError)}
      required={inField ? undefined : ownRequired}
      describedBy={
        inField
          ? ownDescribedBy
          : [
              ownDescribedBy,
              note ? `${messageId}-note` : '',
              shownError ? `${messageId}-error` : '',
            ]
              .filter(Boolean)
              .join(' ') || undefined
      }
      id={id}
      ariaLabel={ariaLabel}
      pickerLabel={pickerLabel}
      disabled={disabled}
      autoComplete={autoComplete}
      min={min}
      max={max}
      disabledDays={disabledDays}
    />
  );

  if (label !== undefined) {
    return (
      <Field label={label} hint={note} error={shownError} required={required}>
        {control(true)}
      </Field>
    );
  }
  // The control of an enclosing Field (or named by ariaLabel): its own note and error follow it.
  return (
    <div className="flex min-w-0 flex-col gap-1">
      {control(false)}
      {note != null && note !== false && (
        <p id={`${messageId}-note`} className="m-0 text-fs-3 text-fg-dim">
          {note}
        </p>
      )}
      {shownError != null && shownError !== false && (
        <p id={`${messageId}-error`} className="m-0 text-fs-3 text-crit">
          {shownError}
        </p>
      )}
    </div>
  );
}
