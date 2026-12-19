// NumberInput — a native number input that reports a number or null. The text being typed is
// kept as a draft, so an intermediate form ("-", "1.") is not replaced by the parsed value.
import { forwardRef, useState } from 'react';
import { controlClass, useFieldControl } from '#ui/components/field/field-control';
import type { NumberInputProps } from './types';

/** The number a field's text denotes, or `null` for an empty or unparsable text. */
export function parseNumber(text: string): number | null {
  if (text.trim() === '') return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

export const NumberInput = forwardRef<HTMLInputElement, NumberInputProps>(function NumberInput(
  { value, onChange, id, invalid, required, 'aria-describedby': describedBy, className, ...rest },
  ref,
) {
  const wiring = useFieldControl({ id, invalid, required, 'aria-describedby': describedBy });
  const [draft, setDraft] = useState(() => (value === null ? '' : String(value)));
  // A value set from outside replaces the draft; one the draft already denotes keeps it.
  if (parseNumber(draft) !== value) setDraft(value === null ? '' : String(value));
  return (
    <input
      {...rest}
      {...wiring}
      ref={ref}
      type="number"
      value={draft}
      onChange={(event) => {
        setDraft(event.target.value);
        onChange(parseNumber(event.target.value));
      }}
      className={`${controlClass} w-full min-w-0 tabular-nums ${className ?? ''}`}
    />
  );
});
