import type { InputHTMLAttributes } from 'react';
import type { ControlWiring } from '#ui/components/field';

type NativeNumberInput = Omit<
  InputHTMLAttributes<HTMLInputElement>,
  | 'value'
  | 'defaultValue'
  | 'onChange'
  | 'type'
  | 'size'
  | 'min'
  | 'max'
  | 'step'
  | keyof ControlWiring
>;

/**
 * A native number control. Inside a `Field` the label, hint, and error wire themselves; outside
 * one, pass `aria-label` (or `aria-labelledby`) to name it.
 */
export interface NumberInputProps extends NativeNumberInput, ControlWiring {
  /** The number, or `null` while the field is empty. */
  value: number | null;
  /** Called with the parsed number, or `null` when the text is empty or not a number. */
  onChange: (value: number | null) => void;
  min?: number;
  max?: number;
  step?: number | 'any';
}
