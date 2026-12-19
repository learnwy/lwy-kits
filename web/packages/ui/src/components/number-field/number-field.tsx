// NumberField — the kit's `NumberInput` over a value that is always a number, with an optional
// unit and slider. An emptied field stays empty while the person types instead of snapping back,
// and only numbers reach `onChange`; a new value from outside (a preset, a clamp, the slider)
// replaces what the field shows.
import { useContext, useState } from 'react';
import { FieldContext } from '#ui/components/field/field-control';
import { NumberInput } from '#ui/components/number-input';
import type { NumberFieldProps } from './types';

export function NumberField({
  value,
  onChange,
  label,
  unit,
  min,
  max,
  step,
  slider,
  id,
  invalid,
  required,
  'aria-describedby': describedBy,
}: NumberFieldProps) {
  const field = useContext(FieldContext);
  const [local, setLocal] = useState<number | null>(value);
  const [shown, setShown] = useState(value);
  if (value !== shown) {
    setShown(value);
    setLocal(value);
  }
  const input = (
    <NumberInput
      id={id}
      invalid={invalid}
      required={required}
      aria-describedby={describedBy}
      aria-label={label}
      value={local}
      min={min}
      max={max}
      step={step}
      onChange={(next) => {
        setLocal(next);
        if (next !== null) onChange(next);
      }}
    />
  );
  return (
    <span className="flex min-w-0 items-center gap-3">
      {slider && (
        <input
          type="range"
          min={min}
          max={max}
          step={step === 'any' ? 'any' : (step ?? 1)}
          value={value}
          aria-label={label}
          aria-labelledby={label ? undefined : field?.labelId}
          onChange={(event) => onChange(Number(event.target.value))}
          className="min-w-0 flex-1 accent-[var(--accent)]"
        />
      )}
      <span className={`flex min-w-0 items-center gap-1.5 ${slider ? 'w-28 flex-none' : 'flex-1'}`}>
        {input}
        {unit != null && <span className="flex-none text-fs-3 text-fg-muted">{unit}</span>}
      </span>
    </span>
  );
}
