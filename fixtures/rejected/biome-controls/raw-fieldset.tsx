// Rejected fixture: a hand-styled <fieldset> without a <legend> (the no-raw-controls plugin); use
// rejects: plugin no-raw-controls
// the kit's `FieldGroup`, or `PresetChips` for a row of preset buttons.
export function Flags({ children }: { children: string }) {
  return (
    <fieldset className="m-0 min-w-0 border-0 p-0" aria-label="Flags">
      {children}
    </fieldset>
  );
}
