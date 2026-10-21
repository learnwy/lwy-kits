// What DateField and DateTimeField share: the draft text kept against a controlled value, the
// typed-date input with its calendar button, and the wording of a reading. Internal to the kit.
import {
  type ReactNode,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';
import { dayDate, type Locale } from '@learnwy/presentation';
import { Button } from '#ui/components/button';
import type { CalendarBounds } from '#ui/components/date-picker';
import { CalendarPanel, useCalendarPopover } from '#ui/components/date-picker/date-picker.calendar';
import { FieldContext } from '#ui/components/field/field-control';
import { TextInput } from '#ui/components/text-input';
import { useI18n } from '#ui/hooks/use-i18n';
import { type DateEntryReading, formatDateTyping } from '#ui/time';
import { dateFieldMessages } from './date-field.strings';

/**
 * A draft (the typed text) beside a controlled `value`. A new `value` replaces the draft unless
 * the draft already means it (the page echoing what the field reported), so a page that keeps
 * its old value while the text is unfinished never snaps the text back.
 */
export function useControlledDraft<D>(
  value: string,
  fromValue: (value: string) => D,
  meaning: (draft: D) => string,
): [D, (draft: D) => void] {
  const [state, setState] = useState(() => ({ prop: value, draft: fromValue(value) }));
  let { draft } = state;
  if (value !== state.prop) {
    draft = meaning(state.draft) === value ? state.draft : fromValue(value);
    setState({ prop: value, draft });
  }
  return [draft, (next: D) => setState((current) => ({ ...current, draft: next }))];
}

/**
 * Reports the draft once it becomes acceptable without an edit: a draft refused under the old
 * `min`, `max`, or `disabledDays` that a moved bound now accepts is reported once, as an edit
 * would. A bound that moves to refuse a reported date reports nothing: the field marks it, and
 * the page keeps the date it can compare against the bound (age-calc's "Correct the highlighted
 * dates"). `current` is the draft's meaning this render; call the returned `reported` with what
 * an edit reported, so the edit is not reported twice. A new `value` from the page is taken as
 * known, so a page's own value is never reported back.
 */
export function useReportOnBoundsChange(
  current: string,
  value: string,
  onChange: (value: string) => void,
): (reported: string) => void {
  const known = useRef({ meaning: current, value });
  useEffect(() => {
    if (value !== known.current.value) {
      known.current = { meaning: current, value };
      return;
    }
    if (current === known.current.meaning) return;
    known.current.meaning = current;
    if (current !== '' && current !== value) onChange(current);
  }, [current, value, onChange]);
  return (reported) => {
    known.current.meaning = reported;
  };
}

export interface DateEntryControlProps extends CalendarBounds {
  text: string;
  /** The text after typing, already formatted. */
  onText: (text: string) => void;
  /** A day picked in the calendar. */
  onPick: (day: string) => void;
  onFocus: () => void;
  onBlur: () => void;
  /** The day the calendar shows as selected. */
  picked: string;
  invalid: boolean;
  required?: boolean;
  describedBy?: string;
  id?: string;
  ariaLabel?: string;
  pickerLabel?: string;
  disabled?: boolean;
  autoComplete?: string;
}

/** The typed-date input and its calendar button, one row that shrinks to a 390 px column. */
export function DateEntryControl({
  text,
  onText,
  onPick,
  onFocus,
  onBlur,
  picked,
  invalid,
  required,
  describedBy,
  id,
  ariaLabel,
  pickerLabel,
  disabled,
  autoComplete,
  min,
  max,
  disabledDays,
}: DateEntryControlProps) {
  const { t } = useI18n(dateFieldMessages);
  const field = useContext(FieldContext);
  const wordId = useId();
  const input = useRef<HTMLInputElement>(null);
  const caret = useRef<number | null>(null);
  const popover = useCalendarPopover();
  // Put the caret back where the reader was after a regroup moved the text under it.
  useLayoutEffect(() => {
    const at = caret.current;
    caret.current = null;
    if (at !== null && input.current && document.activeElement === input.current) {
      input.current.setSelectionRange(at, at);
    }
  });

  const change = (raw: string) => {
    const typed = formatDateTyping(raw, input.current?.selectionStart ?? raw.length);
    if (typed.text !== raw) caret.current = typed.caret;
    onText(typed.text);
  };
  const pick = (day: string) => {
    onPick(day);
    popover.close();
  };

  // The button and its dialog: the caller's name, else "Calendar" and the field's label.
  const labelledBy = pickerLabel || !field ? undefined : `${wordId} ${field.labelId}`;
  const name =
    pickerLabel ?? (ariaLabel ? t('Calendar for {field}', { field: ariaLabel }) : t('Calendar'));
  return (
    <div ref={popover.root} className="relative flex min-w-0 items-center gap-1.5">
      <TextInput
        ref={input}
        id={id}
        value={text}
        onChange={change}
        onFocus={onFocus}
        onBlur={onBlur}
        invalid={invalid}
        required={required}
        aria-describedby={describedBy}
        aria-label={ariaLabel}
        disabled={disabled}
        placeholder="YYYY-MM-DD"
        inputMode="numeric"
        autoComplete={autoComplete ?? 'off'}
        spellCheck={false}
        mono
      />
      <span id={wordId} hidden>
        {t('Calendar')}
      </span>
      <Button
        ref={popover.trigger}
        icon="date"
        label={name}
        aria-labelledby={labelledBy}
        aria-haspopup="dialog"
        aria-expanded={popover.open}
        disabled={disabled}
        onClick={popover.toggle}
        onKeyDown={popover.dismissOnEscape}
      />
      {popover.open && (
        <CalendarPanel
          value={picked}
          onPick={pick}
          label={labelledBy ? undefined : name}
          labelledBy={labelledBy}
          min={min}
          max={max}
          disabledDays={disabledDays}
          onKeyDown={popover.dismissOnEscape}
          onBlur={popover.closeOnFocusOut}
        />
      )}
    </div>
  );
}

type DateFieldTranslate = (
  key: keyof typeof dateFieldMessages,
  parameters?: Record<string, string | number>,
) => string;

/** What the field says about a reading: a note under it, or an error. */
export interface EntryMessage {
  note?: ReactNode;
  error?: ReactNode;
}

/**
 * The note or error for a date reading. An unfinished or unreadable text is an error only once
 * the reader leaves the field; a date that cannot exist, or is out of range, says so at once.
 */
export function describeDate(
  reading: DateEntryReading,
  { focused, unavailable }: { focused: boolean; unavailable: boolean },
  t: DateFieldTranslate,
  locale: Locale,
): EntryMessage {
  switch (reading.kind) {
    case 'empty':
      return {};
    case 'date': {
      const date = longDate(reading.value, locale);
      if (unavailable) return { error: t('{date} cannot be chosen.', { date }) };
      if (reading.canonical) return {};
      if (reading.assumed === 'DMY') {
        return {
          note: t(
            'Read as {date}, taking the day first. Type YYYY-MM-DD if you meant the month first.',
            { date },
          ),
        };
      }
      if (reading.assumed === 'MDY') {
        return {
          note: t(
            'Read as {date}, taking the month first. Type YYYY-MM-DD if you meant the day first.',
            { date },
          ),
        };
      }
      return { note: t('Read as {date}.', { date }) };
    }
    case 'partial':
      return focused
        ? {}
        : { error: t('This date is not finished: type the year, month, and day.') };
    case 'out-of-range': {
      const date = longDate(reading.limit, locale);
      return {
        error:
          reading.bound === 'min'
            ? t('Use a date on or after {date}.', { date })
            : t('Use a date on or before {date}.', { date }),
      };
    }
    case 'invalid': {
      const { problem } = reading;
      switch (problem.kind) {
        case 'day':
          return {
            error: t('{month} has {days} days, so there is no day {day}.', {
              month: monthLabel(problem.year, problem.month, locale),
              days: problem.days,
              day: problem.day,
            }),
          };
        case 'month':
          return {
            error: t('There is no month {month}; months run from 1 to 12.', {
              month: problem.month,
            }),
          };
        case 'year':
          return { error: t('Write the year with four digits, such as 1990.') };
        case 'unreadable':
          return focused
            ? {}
            : { error: t('Type a date such as 1990-03-10, 19900310, or 1990/3/10.') };
      }
    }
  }
}

/** `January 20, 1990` in the reader's language; a civil date at its UTC midnight. */
export function longDate(value: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' }).format(
    dayDate(value),
  );
}

/** `February 1990` in the reader's language. */
function monthLabel(year: number, month: number, locale: Locale): string {
  const first = `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}-01`;
  return new Intl.DateTimeFormat(locale, {
    year: 'numeric',
    month: 'long',
    timeZone: 'UTC',
  }).format(dayDate(first));
}
