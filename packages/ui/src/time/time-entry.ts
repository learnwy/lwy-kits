// Typed times of day: `21:30`, `2130`, `9:30`, `930`, `9.30`, `9 30`, and `9:30 pm`, read as the
// 24-hour `HH:mm`, with a run of digits formatted as it is typed. Pure, like `date-entry.ts`.
import type { TimeEntryReading, TypedText } from './types';
import { caretAfterSameDigit, normalizeWidth } from './typing';

/** An hour, optional minutes after `:`, `.`, or a space, and an optional am/pm mark. */
const TIME = /^(\d{1,4})(?:\s*[:.\s]\s*(\d{0,2}))?\s*(?:([ap])\.?(?:m\.?)?)?$/;

/**
 * Formats a time field as the reader types: digits become `H:mm` or `HH:mm`, the `:` put in when
 * the first minute digit arrives. An hour starting with 3–9 has one digit (`930` is `9:30`);
 * otherwise two (`2130` is `21:30`, `0930` is `09:30`). Other text, and a `:` the reader placed
 * elsewhere (`1:30`), is left as typed for `readTimeEntry`.
 */
export function formatTimeTyping(text: string, caret: number): TypedText {
  const typed = normalizeWidth(text);
  const unchanged = { text: typed, caret };
  if (!/^[\d:]*$/.test(typed)) return unchanged;
  const digits = typed.replace(/:/g, '');
  if (digits === '') return unchanged;
  const hourLength = digits[0] >= '3' ? 1 : 2;
  const colon = typed.indexOf(':');
  if (colon !== -1 && (colon !== hourLength || colon !== typed.lastIndexOf(':'))) {
    return unchanged;
  }
  if (digits.length > hourLength + 2) return unchanged;
  let out = digits.slice(0, hourLength);
  if (digits.length > hourLength) out += `:${digits.slice(hourLength)}`;
  else if (colon !== -1) out += ':';
  return { text: out, caret: caretAfterSameDigit(typed, caret, out, ':') };
}

/**
 * Reads a typed time of day as `HH:mm` (24-hour). The start of a time (`9`, `21:3`) is
 * `partial`; an hour or minute that cannot be one says which.
 */
export function readTimeEntry(text: string): TimeEntryReading {
  const typed = normalizeWidth(text).trim().toLowerCase();
  if (typed === '') return { kind: 'empty' };
  const match = TIME.exec(typed);
  if (!match) return { kind: 'invalid', problem: { kind: 'unreadable' } };
  const [, head, typedTail, meridiem] = match;
  // A separator with no minute after it (`9:`, or the space in `11 pm`) is no minute yet.
  const tail = typedTail === '' ? undefined : typedTail;
  let hourText = head;
  let minuteText = tail;
  if (tail === undefined) {
    if (head.length > 2) {
      hourText = head.slice(0, -2);
      minuteText = head.slice(-2);
    } else if (meridiem !== undefined) {
      minuteText = '00';
    }
  } else if (head.length > 2) {
    return { kind: 'invalid', problem: { kind: 'unreadable' } };
  }
  const hour = Number(hourText);
  const [lowest, highest] = meridiem === undefined ? [0, 23] : [1, 12];
  const hourDone = hourText.length === 2 || minuteText !== undefined;
  if (hourDone && (hour < lowest || hour > highest)) {
    return { kind: 'invalid', problem: { kind: 'hour', hour } };
  }
  if (minuteText === undefined || minuteText.length < 2) return { kind: 'partial' };
  const minute = Number(minuteText);
  if (minute > 59) return { kind: 'invalid', problem: { kind: 'minute', minute } };
  const hour24 = meridiem === undefined ? hour : (hour % 12) + (meridiem === 'p' ? 12 : 0);
  const value = `${String(hour24).padStart(2, '0')}:${String(minute).padStart(2, '0')}`;
  return { kind: 'time', value, canonical: typed === value };
}
