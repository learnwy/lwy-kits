// TextInput — a native single-line input that reports its text, wired by an enclosing Field.
import { forwardRef } from 'react';
import { controlClass, useFieldControl } from '#ui/components/field/field-control';
import type { TextInputProps } from './types';

export const TextInput = forwardRef<HTMLInputElement, TextInputProps>(function TextInput(
  {
    value,
    onChange,
    type = 'text',
    mono = false,
    id,
    invalid,
    required,
    'aria-describedby': describedBy,
    className,
    ...rest
  },
  ref,
) {
  const wiring = useFieldControl({ id, invalid, required, 'aria-describedby': describedBy });
  return (
    <input
      {...rest}
      {...wiring}
      ref={ref}
      type={type}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      className={`${controlClass} w-full min-w-0 ${mono ? 'font-mono' : ''} ${className ?? ''}`}
    />
  );
});
