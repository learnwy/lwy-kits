import type { ReactNode } from 'react';

export interface FieldProps {
  /** The visible label; it names the control inside the field. */
  label: ReactNode;
  /** A short help text under the control, read as part of its description. */
  hint?: ReactNode;
  /** The validation message; when present the control is marked invalid and described by it. */
  error?: ReactNode;
  /** Marks the control required (native `required`, announced by assistive technology). */
  required?: boolean;
  /**
   * One kit control: `TextInput`, `TextArea`, `NumberInput`, `Select`, `DateField`,
   * `DateTimeField`, or `DatePicker`.
   */
  children: ReactNode;
}

/** What a control inside a `Field` reads to wire its id, description, and validity. */
export interface FieldControl {
  id: string;
  /** The label's own id, for a second control the label also names (a slider, a picker). */
  labelId: string;
  /** Space-separated ids of the hint and the error, when they are shown. */
  describedBy?: string;
  invalid: boolean;
  required: boolean;
}

/** The props every kit control accepts to wire itself without a `Field`. */
export interface ControlWiring {
  id?: string;
  /** Marks the control invalid (aria-invalid) outside a `Field` that has an error. */
  invalid?: boolean;
  required?: boolean;
  'aria-describedby'?: string;
}
