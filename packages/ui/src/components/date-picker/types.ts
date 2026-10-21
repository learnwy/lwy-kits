/** Which days a calendar offers. Every date is a civil `YYYY-MM-DD` string. */
export interface CalendarBounds {
  /** The first day that can be picked, inclusive; the calendar does not page before its month. */
  min?: string;
  /** The last day that can be picked, inclusive; the calendar does not page past its month. */
  max?: string;
  /** Days inside `min`–`max` that cannot be picked (a holiday list, a booked day). */
  disabledDays?: (day: string) => boolean;
}

export interface DatePickerProps extends CalendarBounds {
  /** The picked day, `YYYY-MM-DD`, or empty for none. */
  value: string;
  /** Called with the picked day, `YYYY-MM-DD`. */
  onChange: (v: string) => void;
  /** Disables Saturdays and Sundays. */
  workdayOnly?: boolean;
  /**
   * The picker's accessible name (the button shows only the date). Required outside a `Field`;
   * inside one, the Field's label names it.
   */
  ariaLabel?: string;
  /** Disables the whole control. */
  disabled?: boolean;
}
