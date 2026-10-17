// Field — a label, an optional hint, and an optional error around one kit control. The control
// reads the wiring from context: the label names it (htmlFor), the hint and error describe it
// (aria-describedby), and an error marks it invalid (aria-invalid).
import { useId, useMemo } from 'react';
import { FieldContext } from './field-control';
import type { FieldControl, FieldProps } from './types';

export function Field({ label, hint, error, required = false, children }: FieldProps) {
  const id = useId();
  const hintId = `${id}-hint`;
  const errorId = `${id}-error`;
  const labelId = `${id}-label`;
  const hasHint = hint != null && hint !== false;
  const hasError = error != null && error !== false;
  const describedBy = [hasHint ? hintId : '', hasError ? errorId : ''].filter(Boolean).join(' ');
  const control = useMemo<FieldControl>(
    () => ({ id, labelId, describedBy: describedBy || undefined, invalid: hasError, required }),
    [id, labelId, describedBy, hasError, required],
  );
  return (
    <div className="flex min-w-0 flex-col gap-1">
      {/* The label keeps the caller's case: a transform would turn λ into Λ and ignores
          scripts without case, so the kit never changes the case of caller text. */}
      <label id={labelId} htmlFor={id} className="text-fs-3 font-semibold text-fg-dim">
        {label}
        {required && (
          <span aria-hidden="true" className="ml-0.5 text-crit">
            *
          </span>
        )}
      </label>
      <FieldContext.Provider value={control}>{children}</FieldContext.Provider>
      {hasHint && (
        <p id={hintId} className="m-0 text-fs-3 text-fg-dim">
          {hint}
        </p>
      )}
      {hasError && (
        <p id={errorId} className="m-0 text-fs-3 text-crit">
          {error}
        </p>
      )}
    </div>
  );
}
