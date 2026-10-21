// DateTimeField — a wall-clock date and time under one label: DateField's typed date and calendar
// beside a typed time of day (`2130` → `21:30` as typed, `9:30 pm`, `9.30`). The value is
// `YYYY-MM-DDTHH:mm` with no zone, reported once both parts read and the moment is inside
// `min`–`max`, else empty.
import { type ReactNode, useContext, useId, useLayoutEffect, useRef, useState } from 'react';
import { dayDate, formatTimeOfDay, type Locale } from '@learnwy/presentation';
import {
  DateEntryControl,
  describeDate,
  type EntryMessage,
  useControlledDraft,
  useReportOnBoundsChange,
} from '#ui/components/date-field/date-field.entry';
import { dateFieldMessages } from '#ui/components/date-field/date-field.strings';
import { Field } from '#ui/components/field';
import { FieldContext } from '#ui/components/field/field-control';
import { TextInput } from '#ui/components/text-input';
import { useI18n } from '#ui/hooks/use-i18n';
import { useLocaleSettings } from '#ui/hooks/use-locale-settings';
import {
  formatTimeTyping,
  readDateEntry,
  readerDateOrder,
  readTimeEntry,
  type TimeEntryReading,
} from '#ui/time';
import { dateTimeFieldMessages } from './date-time-field.strings';
import type { DateTimeFieldProps } from './types';

interface Draft {
  date: string;
  time: string;
}

type Part = 'date' | 'time';

const split = (value: string): Draft => ({ date: value.slice(0, 10), time: value.slice(11, 16) });

/**
 * A wall-clock date and time with no zone. `onChange` hears `YYYY-MM-DDTHH:mm` once both parts
 * read and the moment is inside `min`–`max`, and `''` otherwise.
 *
 * @example
 * ```tsx
 * <DateTimeField label={t('Departure (home clock)')} value={departure} onChange={setDeparture} />
 * ```
 */
export function DateTimeField({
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
  id,
  'aria-describedby': ownDescribedBy,
}: DateTimeFieldProps) {
  const { t: dateText, locale } = useI18n(dateFieldMessages);
  const { t } = useI18n(dateTimeFieldMessages);
  const { region, hourCycle } = useLocaleSettings();
  const field = useContext(FieldContext);
  const order = readerDateOrder(region, locale);
  const readDate = (text: string) =>
    readDateEntry(text, { order, min: min?.slice(0, 10), max: max?.slice(0, 10) });
  const combine = (draft: Draft) => {
    const date = readDate(draft.date);
    const time = readTimeEntry(draft.time);
    if (date.kind !== 'date' || time.kind !== 'time' || disabledDays?.(date.value)) return '';
    const moment = `${date.value}T${time.value}`;
    return (min && moment < min) || (max && moment > max) ? '' : moment;
  };
  const [draft, setDraft] = useControlledDraft(value, split, combine);
  const [focused, setFocused] = useState<Part | null>(null);
  const [left, setLeft] = useState(false);
  const ids = useId();
  const timeInput = useRef<HTMLInputElement>(null);
  const caret = useRef<number | null>(null);
  useLayoutEffect(() => {
    const at = caret.current;
    caret.current = null;
    if (at !== null && timeInput.current && document.activeElement === timeInput.current) {
      timeInput.current.setSelectionRange(at, at);
    }
  });

  const dateReading = readDate(draft.date);
  const timeReading = readTimeEntry(draft.time);
  const reportedByEdit = useReportOnBoundsChange(combine(draft), value, onChange);
  const commit = (next: Draft) => {
    setDraft(next);
    const reported = combine(next);
    reportedByEdit(reported);
    if (reported !== value) onChange(reported);
  };
  const typeTime = (raw: string) => {
    const typed = formatTimeTyping(raw, timeInput.current?.selectionStart ?? raw.length);
    if (typed.text !== raw) caret.current = typed.caret;
    commit({ ...draft, time: typed.text });
  };
  const leave = (part: Part) => {
    setFocused(null);
    setLeft(true);
    if (part === 'date' && dateReading.kind === 'date') {
      if (!dateReading.canonical && dateReading.assumed === undefined) {
        setDraft({ ...draft, date: dateReading.value });
      }
    } else if (part === 'time' && timeReading.kind === 'time' && !timeReading.canonical) {
      setDraft({ ...draft, time: timeReading.value });
    }
  };

  const unavailable = dateReading.kind === 'date' && Boolean(disabledDays?.(dateReading.value));
  const dateMessage = describeDate(
    dateReading,
    { focused: focused === 'date', unavailable },
    dateText,
    locale,
  );
  const timeMessage = describeTime(timeReading, focused === 'time', t, locale, hourCycle);
  const required = Boolean(ownRequired || field?.required);
  const settled = focused === null;
  const dateEmpty = dateReading.kind === 'empty';
  const timeEmpty = timeReading.kind === 'empty';
  let partError: string | undefined;
  if (settled && left && dateEmpty !== timeEmpty) {
    partError = dateEmpty ? t('Add the date.') : t('Add the time.');
  } else if (settled && left && dateEmpty && timeEmpty && required) {
    partError = t('Enter a date and time.');
  }
  const moment =
    dateReading.kind === 'date' && timeReading.kind === 'time'
      ? `${dateReading.value}T${timeReading.value}`
      : '';
  let rangeError: string | undefined;
  if (moment && min && moment < min) {
    rangeError = t('Use a time on or after {when}.', { when: momentText(min, locale, hourCycle) });
  } else if (moment && max && moment > max) {
    rangeError = t('Use a time on or before {when}.', { when: momentText(max, locale, hourCycle) });
  }
  const shownError =
    dateMessage.error ?? timeMessage.error ?? partError ?? rangeError ?? error ?? undefined;
  const note = dateMessage.note ?? timeMessage.note ?? hint;
  const hasNote = note != null && note !== false;
  const hasError = shownError != null && shownError !== false;

  // Without `label` the field is an enclosing Field's control (or named by ariaLabel) and shows
  // its own note and error under the boxes.
  const own = label === undefined;
  const describedBy =
    [ownDescribedBy, own && hasNote ? `${ids}-note` : '', own && hasError ? `${ids}-error` : '']
      .filter(Boolean)
      .join(' ') || undefined;
  const invalid = own && hasError;

  const body = (labelId: string | undefined) => (
    <div className="flex min-w-0 flex-wrap items-start gap-2">
      <div className="min-w-0 flex-[2_1_12rem]">
        <DateEntryControl
          text={draft.date}
          onText={(date) => commit({ ...draft, date })}
          onPick={(date) => commit({ ...draft, date })}
          onFocus={() => setFocused('date')}
          onBlur={() => leave('date')}
          picked={
            dateReading.kind === 'date' || dateReading.kind === 'out-of-range'
              ? dateReading.value
              : ''
          }
          invalid={invalid}
          required={own ? ownRequired : undefined}
          describedBy={describedBy}
          id={id}
          ariaLabel={ariaLabel}
          pickerLabel={pickerLabel}
          disabled={disabled}
          min={min?.slice(0, 10)}
          max={max?.slice(0, 10)}
          disabledDays={disabledDays}
        />
      </div>
      <div className="min-w-0 flex-[1_1_6rem]">
        <span id={`${ids}-time`} hidden>
          {t('Time')}
        </span>
        <TextInput
          ref={timeInput}
          id={`${ids}-time-input`}
          value={draft.time}
          onChange={typeTime}
          onFocus={() => setFocused('time')}
          onBlur={() => leave('time')}
          invalid={invalid}
          required={own ? ownRequired : undefined}
          aria-describedby={describedBy}
          aria-labelledby={labelId ? `${labelId} ${ids}-time` : undefined}
          aria-label={labelId ? undefined : t('Time for {field}', { field: ariaLabel ?? '' })}
          disabled={disabled}
          placeholder="HH:MM"
          // A 12-hour reader may type "pm"; a 24-hour one only digits.
          inputMode={hourCycle === 'h12' ? 'text' : 'numeric'}
          autoComplete="off"
          spellCheck={false}
          mono
        />
      </div>
    </div>
  );

  if (!own) {
    return (
      <Field label={label} hint={note} error={shownError} required={required}>
        <FieldLabelled render={body} />
      </Field>
    );
  }
  return (
    <div className="flex min-w-0 flex-col gap-1">
      {body(field?.labelId)}
      {hasNote && (
        <p id={`${ids}-note`} className="m-0 text-fs-3 text-fg-dim">
          {note}
        </p>
      )}
      {hasError && (
        <p id={`${ids}-error`} className="m-0 text-fs-3 text-crit">
          {shownError}
        </p>
      )}
    </div>
  );
}

/** Renders `render` with the label id of the Field around it. */
function FieldLabelled({ render }: { render: (labelId: string | undefined) => ReactNode }) {
  return render(useContext(FieldContext)?.labelId);
}

type TimeTranslate = (
  key: keyof typeof dateTimeFieldMessages,
  parameters?: Record<string, string | number>,
) => string;

/** The note or error for a time reading; unfinished or unreadable text waits for blur. */
function describeTime(
  reading: TimeEntryReading,
  focused: boolean,
  t: TimeTranslate,
  locale: Locale,
  hourCycle: 'h12' | 'h23',
): EntryMessage {
  switch (reading.kind) {
    case 'empty':
      return {};
    case 'time': {
      if (reading.canonical) return {};
      const [hour, minute] = reading.value.split(':').map(Number);
      const time = formatTimeOfDay({ hour, minute }, locale, hourCycle);
      return { note: t('Time read as {time}.', { time }) };
    }
    case 'partial':
      return focused ? {} : { error: t('This time is not finished: type the hour and minutes.') };
    case 'invalid': {
      const { problem } = reading;
      if (problem.kind === 'hour') {
        return {
          error: t('There is no hour {hour}; hours run from 0 to 23, or 1 to 12 with am or pm.', {
            hour: problem.hour,
          }),
        };
      }
      if (problem.kind === 'minute') {
        return {
          error: t('There is no minute {minute}; minutes run from 0 to 59.', {
            minute: problem.minute,
          }),
        };
      }
      return focused ? {} : { error: t('Type a time such as 09:30, 2130, or 9:30 pm.') };
    }
  }
}

/** `January 20, 1990 at 9:30 PM` in the reader's language and clock; no zone is involved. */
function momentText(moment: string, locale: Locale, hourCycle: 'h12' | 'h23'): string {
  const [hour, minute] = moment.slice(11, 16).split(':').map(Number);
  const at = dayDate(moment.slice(0, 10)).getTime() + (hour * 60 + minute) * 60_000;
  return new Intl.DateTimeFormat(locale, {
    dateStyle: 'long',
    timeStyle: 'short',
    hourCycle,
    timeZone: 'UTC',
  }).format(at);
}
