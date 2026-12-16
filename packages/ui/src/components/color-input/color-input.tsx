// ColorInput — one colour as the browser's native picker beside a hex `TextInput`. The text
// field keeps what is typed until it is a hex colour (`parseHex`), marked invalid meanwhile; a
// pick, or a new value from outside, replaces it.
import { parseHex } from '@learnwy/presentation';
import { useContext, useId, useState } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { FieldContext } from '#ui/components/field/field-control';
import { TextInput } from '#ui/components/text-input';
import { colorInputMessages } from './color-input.strings';
import type { ColorInputProps } from './types';

export function ColorInput({
  value,
  onChange,
  label,
  id,
  invalid,
  required,
  'aria-describedby': describedBy,
}: ColorInputProps) {
  const { t } = useI18n(colorInputMessages);
  const field = useContext(FieldContext);
  const pickerWord = useId();
  const [draft, setDraft] = useState(value);
  const [shown, setShown] = useState(value);
  // A new value from outside replaces the draft unless the draft already denotes it; a
  // half-typed draft stays while the value has not changed.
  if (value !== shown) {
    setShown(value);
    if (parseHex(draft) !== value) setDraft(value);
  }
  return (
    <span className="flex min-w-0 items-center gap-2">
      <input
        type="color"
        value={value}
        aria-label={label ? t('colorInput.picker', { name: label }) : undefined}
        // In a Field the picker is "<label> picker", so it and the hex field differ by name.
        aria-labelledby={label || !field ? undefined : `${field.labelId} ${pickerWord}`}
        onChange={(event) => onChange(event.target.value.toLowerCase())}
        className="h-8 w-10 flex-none cursor-pointer rounded-[var(--radius-sm)] border border-border bg-panel p-0.5"
      />
      {!label && field && (
        <span id={pickerWord} hidden>
          {t('colorInput.picker.word')}
        </span>
      )}
      <span className="w-24 min-w-0">
        <TextInput
          mono
          id={id}
          required={required}
          aria-describedby={describedBy}
          value={draft}
          invalid={invalid || parseHex(draft) === null}
          spellCheck={false}
          autoComplete="off"
          maxLength={7}
          aria-label={label ? t('colorInput.hex', { name: label }) : undefined}
          onChange={(text) => {
            setDraft(text);
            const hex = parseHex(text);
            if (hex) onChange(hex);
          }}
        />
      </span>
    </span>
  );
}
