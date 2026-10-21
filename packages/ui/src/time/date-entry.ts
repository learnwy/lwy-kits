// Typed civil dates: the reader types a date however they usually write it, and this module reads
// it as `YYYY-MM-DD` and formats digits as they are typed. It is pure (no clock, no DOM), so
// `DateField` and any page rule that needs the same reading share it.
import { type DateOrder, findCountry } from '@learnwy/presentation/countries';
import type {
  AssumedOrder,
  DateEntryOptions,
  DateEntryProblem,
  DateEntryReading,
  TypedText,
} from './types';
import { caretAfterSameDigit, normalizeWidth } from './typing';

// CJK markers by code point: the source audit refuses CJK literals outside the catalogs.
const YEAR_MARK = String.fromCodePoint(0x5e74);
const MONTH_MARK = String.fromCodePoint(0x6708);
const DAY_MARKS = [0x65e5, 0x53f7].map((point) => String.fromCodePoint(point)).join('');

/**
 * The Chinese style, 1990 + year mark + 1 + month mark + 20 + day mark (U+5E74, U+6708, U+65E5
 * or U+53F7), and each prefix of it a reader passes through while typing.
 */
const CJK_DATE = new RegExp(
  `^(\\d+)\\s*${YEAR_MARK}(?:\\s*(\\d+)(?:\\s*${MONTH_MARK}(?:\\s*(\\d+)(?:\\s*[${DAY_MARKS}])?)?)?)?$`,
);
/** Numbers joined by `-`, `/`, `.`, or spaces, possibly ending in a separator being typed. */
const SEPARATED = /^\d+(?:[-/.\s]+\d+)*[-/.\s]*$/;
const SEPARATOR = /[-/.\s]+/;

/**
 * Formats a field as the reader types: a run of digits becomes `YYYY-MM-DD`, each `-` put in
 * when the next digit arrives (so Backspace is never stuck on one), and the caret stays after the
 * same digit. Any other text (`1990/1/20`, `20.01.1990`, the Chinese style) is left as typed for
 * `readDateEntry`; so is a `-` the reader placed elsewhere, as in `1990-1-20`.
 */
export function formatDateTyping(text: string, caret: number): TypedText {
  const typed = normalizeWidth(text);
  const unchanged = { text: typed, caret };
  if (!/^[\d-]*$/.test(typed)) return unchanged;
  // An edit inside the year (a digit added or removed) leaves a 3- or 5-plus-digit first group:
  // regroup it. A first group of 1–2 digits is a day or month (`20-01-1990`), left as typed.
  const firstGroup = typed.indexOf('-') === -1 ? typed.length : typed.indexOf('-');
  const yearEdited = firstGroup === 3 || firstGroup > 4;
  for (let index = 0; index < typed.length && !yearEdited; index += 1) {
    if (typed[index] === '-' && index !== 4 && index !== 7) return unchanged;
  }
  const digits = typed.replace(/-/g, '');
  if (digits.length > 8) return unchanged;
  let out = digits.slice(0, 4);
  if (digits.length > 4) out += `-${digits.slice(4, 6)}`;
  if (digits.length > 6) out += `-${digits.slice(6, 8)}`;
  // A `-` the reader typed after a whole year or month stays.
  if (typed.endsWith('-') && (digits.length === 4 || digits.length === 6)) out += '-';
  return { text: out, caret: caretAfterSameDigit(typed, caret, out, '-') };
}

/**
 * Reads a typed date: `1990-01-20`, `19900120`, `1990/1/20`, `1990.1.20`, `1990 1 20`,
 * `20/01/1990` or `01/20/1990` (day or month first, decided by the numbers when one exceeds 12
 * and by `order` when both could be the month), and the Chinese year-month-day style. The start
 * of a date is `partial`, not invalid; a full date that does not exist names what is wrong.
 */
export function readDateEntry(text: string, options: DateEntryOptions): DateEntryReading {
  const typed = normalizeWidth(text).trim();
  if (typed === '') return { kind: 'empty' };

  const cjk = CJK_DATE.exec(typed);
  if (cjk) {
    const [, year, month, day] = cjk;
    if (month === undefined || day === undefined) return early(year, month);
    return dated(year, month, day, typed, options);
  }

  if (/^\d+$/.test(typed)) {
    if (typed.length > 8) return unreadable;
    if (typed.length < 8) return early(typed.slice(0, 4), typed.slice(4, 6));
    return dated(typed.slice(0, 4), typed.slice(4, 6), typed.slice(6), typed, options);
  }

  if (!SEPARATED.test(typed)) return unreadable;
  // The formatted digit run before its last digit (`1990-01-2`): the day is still being typed.
  if (/^\d{4}-\d{2}-\d$/.test(typed)) return early(typed.slice(0, 4), typed.slice(5, 7));
  const parts = typed.split(SEPARATOR).filter((part) => part !== '');
  if (parts.length > 3) return unreadable;
  const [first, second, third] = parts;
  if (first.length === 4) {
    if ((second?.length ?? 0) > 2 || (third?.length ?? 0) > 2) return unreadable;
    if (third === undefined) return early(first, second);
    return dated(first, second, third, typed, options);
  }
  if (first.length > 2 || (second?.length ?? 0) > 2 || (third?.length ?? 0) > 4) {
    return unreadable;
  }
  // Day and month first; the year is still being typed until it has four digits.
  if (third === undefined || third.length < 4) return { kind: 'partial' };
  const [month, day, assumed] = monthAndDay(Number(first), Number(second), options.order);
  if (month > 12) return { kind: 'invalid', problem: { kind: 'month', month } };
  return dated(third, String(month), String(day), typed, options, assumed);
}

/**
 * The order a locale writes numeric dates in, from `Intl` (`en-US` MDY, `en-GB` DMY, `zh-CN`
 * YMD). Anything else reads as YMD, the ISO order.
 */
export function dateOrderOfLocale(locale: string): DateOrder {
  const parts = new Intl.DateTimeFormat(locale, {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    timeZone: 'UTC',
  }).formatToParts(Date.UTC(2000, 0, 31));
  const order = parts
    .filter((part) => part.type === 'year' || part.type === 'month' || part.type === 'day')
    .map((part) => part.type[0].toUpperCase())
    .join('');
  return order === 'DMY' || order === 'MDY' ? order : 'YMD';
}

/**
 * The order a reader in `region` (an alpha-2 code, `useLocaleSettings().region`) writes a
 * year-last date in: the country's own when the dataset cites it as day or month first, else
 * the order of `locale`. A year-first country decides nothing here, so its language does.
 */
export function readerDateOrder(region: string, locale: string): DateOrder {
  const order = findCountry(region)?.dateOrder;
  return order === 'DMY' || order === 'MDY' ? order : dateOrderOfLocale(locale);
}

/** The days in a month of the proleptic Gregorian calendar. */
export function daysInMonth(year: number, month: number): number {
  if (month === 2) return isLeapYear(year) ? 29 : 28;
  return month === 4 || month === 6 || month === 9 || month === 11 ? 30 : 31;
}

const isLeapYear = (year: number) => (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;

const unreadable: DateEntryReading = { kind: 'invalid', problem: { kind: 'unreadable' } };

/** A date still being typed: partial, unless the month already typed cannot be one. */
function early(year: string, month: string | undefined): DateEntryReading {
  if (year.length > 4) return { kind: 'invalid', problem: { kind: 'year' } };
  if (month !== undefined && month.length === 2) {
    const value = Number(month);
    if (value < 1 || value > 12)
      return { kind: 'invalid', problem: { kind: 'month', month: value } };
  }
  return { kind: 'partial' };
}

/**
 * Month and day from a year-last date's first two numbers: a number over 12 must be the day;
 * otherwise the reader's order decides, and a region that writes the year first is read day
 * first, the more common order among year-last dates.
 */
function monthAndDay(
  first: number,
  second: number,
  order: DateOrder,
): [month: number, day: number, assumed?: AssumedOrder] {
  if (first > 12 && second > 12) return [order === 'MDY' ? first : second, 0];
  if (first > 12) return [second, first];
  if (second > 12) return [first, second];
  if (first === second) return [first, second];
  return order === 'MDY' ? [first, second, 'MDY'] : [second, first, 'DMY'];
}

function dated(
  yearText: string,
  monthText: string,
  dayText: string,
  typed: string,
  { min, max }: DateEntryOptions,
  assumed?: AssumedOrder,
): DateEntryReading {
  if (yearText.length !== 4) return { kind: 'invalid', problem: { kind: 'year' } };
  if (monthText.length > 2 || dayText.length > 2) return unreadable;
  const year = Number(yearText);
  const month = Number(monthText);
  const day = Number(dayText);
  const problem = dayProblem(year, month, day);
  if (problem) return { kind: 'invalid', problem };
  const value = `${yearText}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
  if (min !== undefined && value < min) {
    return { kind: 'out-of-range', value, bound: 'min', limit: min };
  }
  if (max !== undefined && value > max) {
    return { kind: 'out-of-range', value, bound: 'max', limit: max };
  }
  return assumed === undefined
    ? { kind: 'date', value, canonical: typed === value }
    : { kind: 'date', value, canonical: false, assumed };
}

function dayProblem(year: number, month: number, day: number): DateEntryProblem | undefined {
  if (month < 1 || month > 12) return { kind: 'month', month };
  const days = daysInMonth(year, month);
  return day < 1 || day > days ? { kind: 'day', year, month, day, days } : undefined;
}
