import type { DateOrder } from '@learnwy/presentation/countries';

export type { DateOrder } from '@learnwy/presentation/countries';

/** A point in time: a `Date`, Unix milliseconds, or an ISO 8601 string as the daemon sends it. */
export type Instant = Date | number | string;

export interface InstantOptions {
  /** The IANA time zone to show the instant in (`Asia/Shanghai`, `UTC`); the runtime's when absent. */
  zone?: string;
  /** Whether to show seconds. Default false. */
  seconds?: boolean;
  /** 12- or 24-hour clock; the locale's own when absent (pass `useLocaleSettings().hourCycle`). */
  hourCycle?: 'h12' | 'h23';
}

/** The order assumed for a year-last date whose first two numbers could each be the month. */
export type AssumedOrder = 'DMY' | 'MDY';

/** A field's text with the caret position (a UTF-16 offset into `text`). */
export interface TypedText {
  text: string;
  caret: number;
}

/** What `readDateEntry` needs besides the text. All dates are civil `YYYY-MM-DD` strings. */
export interface DateEntryOptions {
  /**
   * The reader's order (`readerDateOrder`), which decides a year-last date when both orders
   * are possible.
   */
  order: DateOrder;
  /** The first allowed date, inclusive. */
  min?: string;
  /** The last allowed date, inclusive. */
  max?: string;
}

/** Why the text names no date. */
export type DateEntryProblem =
  /** Neither a known shape nor the start of one. */
  | { kind: 'unreadable' }
  /** The year is not written with four digits. */
  | { kind: 'year' }
  /** A month outside 1–12. */
  | { kind: 'month'; month: number }
  /** A day the month does not have (30 February, 31 April, day 0). */
  | { kind: 'day'; year: number; month: number; day: number; days: number };

/** What a typed date reads as. */
export type DateEntryReading =
  | { kind: 'empty' }
  /** The start of a date, such as `1990-0` or `20/1/19`: not an error while typing. */
  | { kind: 'partial' }
  | {
      kind: 'date';
      /** The civil date, `YYYY-MM-DD`. */
      value: string;
      /** The text is exactly `value`. */
      canonical: boolean;
      /** Set when the first two numbers could be either day or month, naming the order used. */
      assumed?: AssumedOrder;
    }
  | { kind: 'invalid'; problem: DateEntryProblem }
  | { kind: 'out-of-range'; value: string; bound: 'min' | 'max'; limit: string };

/** Why the text names no time of day. */
export type TimeEntryProblem =
  /** Neither a known shape nor the start of one. */
  | { kind: 'unreadable' }
  /** An hour outside 0–23 (1–12 with am or pm). */
  | { kind: 'hour'; hour: number }
  /** A minute outside 0–59. */
  | { kind: 'minute'; minute: number };

/** What a typed time of day reads as. */
export type TimeEntryReading =
  | { kind: 'empty' }
  /** The start of a time, such as `9` or `21:3`: not an error while typing. */
  | { kind: 'partial' }
  | {
      kind: 'time';
      /** The 24-hour wall-clock time, `HH:mm`. */
      value: string;
      /** The text is exactly `value`. */
      canonical: boolean;
    }
  | { kind: 'invalid'; problem: TimeEntryProblem };
