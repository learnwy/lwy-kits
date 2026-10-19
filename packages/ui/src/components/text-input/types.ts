import type { InputHTMLAttributes } from 'react';
import type { ControlWiring } from '#ui/components/field';

/** The text-like input types; numbers use `NumberInput`, dates `DatePicker`, choices `Select`. */
export type TextInputType = 'text' | 'search' | 'email' | 'url' | 'password' | 'tel';

type NativeInput = Omit<
  InputHTMLAttributes<HTMLInputElement>,
  'value' | 'defaultValue' | 'onChange' | 'type' | 'size' | keyof ControlWiring
>;

/**
 * A single-line text control. Inside a `Field` the label, hint, and error wire themselves;
 * outside one, pass `aria-label` (or `aria-labelledby`) to name it.
 */
export interface TextInputProps extends NativeInput, ControlWiring {
  value: string;
  onChange: (value: string) => void;
  type?: TextInputType;
  /** Monospace text, for paths, ids, and code. */
  mono?: boolean;
}
