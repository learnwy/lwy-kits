import type { ReactNode } from 'react';
import type { CalendarBounds } from '#ui/components/date-picker';
import type { ControlWiring } from '#ui/components/field';

/**
 * A civil date typed or picked. With `label` it is its own `Field`; without one it is the
 * control of an enclosing `Field` (whose label names it) or, alone, named by `ariaLabel`.
 */
export interface DateFieldProps extends CalendarBounds, ControlWiring {
  /** The date, `YYYY-MM-DD`, or empty while the field names no acceptable date. */
  value: string;
  /**
   * Called with `YYYY-MM-DD` once the text names an acceptable date (inside `min`–`max`, not a
   * disabled day), and with an empty string when it stops naming one.
   */
  onChange: (value: string) => void;
  /** The visible label; the field renders its own `Field` around the control. */
  label?: ReactNode;
  /** The help under the field while the text needs no comment of its own. */
  hint?: ReactNode;
  /** The page's own message (a rule across fields), shown when the text itself is fine. */
  error?: ReactNode;
  /** The accessible name outside any `Field` and without `label`. */
  ariaLabel?: string;
  /** The calendar button's accessible name; "Calendar" plus the field's label by default. */
  pickerLabel?: string;
  disabled?: boolean;
  autoComplete?: string;
}
