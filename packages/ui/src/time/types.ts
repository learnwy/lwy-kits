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
