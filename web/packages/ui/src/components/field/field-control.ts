// The wiring a Field hands its control: one id for the label, the hint and error ids for
// aria-describedby, and the invalid and required flags. Each kit control merges it with its own
// props, so a control works the same inside and outside a Field.
import { createContext, useContext } from 'react';
import type { ControlWiring, FieldControl } from './types';

export const FieldContext = createContext<FieldControl | null>(null);

/** The control attributes after merging the enclosing Field (if any) with the control's props. */
export interface ControlAttributes {
  id?: string;
  'aria-describedby'?: string;
  'aria-invalid'?: true;
  required?: boolean;
}

/** Merges the enclosing Field's wiring with the control's own props; the props win for the id. */
export function useFieldControl(own: ControlWiring): ControlAttributes {
  const field = useContext(FieldContext);
  const describedBy = [field?.describedBy, own['aria-describedby']].filter(Boolean).join(' ');
  const invalid = Boolean(own.invalid || field?.invalid);
  const required = Boolean(own.required || field?.required);
  return {
    id: own.id ?? field?.id,
    'aria-describedby': describedBy || undefined,
    'aria-invalid': invalid ? true : undefined,
    required: required || undefined,
  };
}

/** The shared look of the kit's text-like controls; the invalid state reads the crit token. */
export const controlClass =
  'rounded-[var(--radius-sm)] border border-border bg-panel px-2.5 py-1.5 text-fs-4 text-fg ' +
  'placeholder:text-fg-dim disabled:cursor-not-allowed disabled:opacity-50 ' +
  'aria-[invalid=true]:border-crit';
