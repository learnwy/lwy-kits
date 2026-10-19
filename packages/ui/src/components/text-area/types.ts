import type { TextareaHTMLAttributes } from 'react';
import type { ControlWiring } from '#ui/components/field';

type NativeTextArea = Omit<
  TextareaHTMLAttributes<HTMLTextAreaElement>,
  'value' | 'defaultValue' | 'onChange' | keyof ControlWiring
>;

/**
 * A multi-line text control. Inside a `Field` the label, hint, and error wire themselves;
 * outside one, pass `aria-label` (or `aria-labelledby`) to name it.
 */
export interface TextAreaProps extends NativeTextArea, ControlWiring {
  value: string;
  onChange: (value: string) => void;
  /** Monospace text, for JSON, logs, and code. */
  mono?: boolean;
}
