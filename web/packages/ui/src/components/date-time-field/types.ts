import type { ReactNode } from 'react';
import type { CalendarBounds } from '#ui/components/date-picker';
import type { ControlWiring } from '#ui/components/field';

/**
 * A wall-clock date and time with no zone, `YYYY-MM-DDTHH:mm`: a `DateField`'s typed date and
 * calendar beside a typed time of day. The zone is the page's to state (a home clock, a
 * destination clock).
 */
export interface DateTimeFieldProps
  extends Omit<CalendarBounds, 'min' | 'max'>,
    Omit<ControlWiring, 'invalid'> {
  /** `YYYY-MM-DDTHH:mm`, or empty while the field names no acceptable date and time. */
  value: string;
  /** Called with `YYYY-MM-DDTHH:mm` once both parts are acceptable, and with `''` when not. */
  onChange: (value: string) => void;
  /** The visible label; the field renders its own `Field` around both boxes. */
  label?: ReactNode;
  hint?: ReactNode;
  /** The page's own message (a rule across fields), shown when the text itself is fine. */
  error?: ReactNode;
  /** The accessible name outside any `Field` and without `label`. */
  ariaLabel?: string;
  /** The first allowed moment, `YYYY-MM-DDTHH:mm`, inclusive; its date bounds the calendar. */
  min?: string;
  /** The last allowed moment, `YYYY-MM-DDTHH:mm`, inclusive. */
  max?: string;
  /** The calendar button's accessible name; "Calendar" plus the field's label by default. */
  pickerLabel?: string;
  disabled?: boolean;
}
