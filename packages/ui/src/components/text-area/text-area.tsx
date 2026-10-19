// TextArea — a native multi-line input that reports its text, wired by an enclosing Field.
import { forwardRef } from 'react';
import { controlClass, useFieldControl } from '#ui/components/field/field-control';
import type { TextAreaProps } from './types';

export const TextArea = forwardRef<HTMLTextAreaElement, TextAreaProps>(function TextArea(
  {
    value,
    onChange,
    mono = false,
    rows = 4,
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
    <textarea
      {...rest}
      {...wiring}
      ref={ref}
      rows={rows}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      className={`${controlClass} block w-full min-w-0 resize-y ${mono ? 'font-mono' : ''} ${className ?? ''}`}
    />
  );
});
