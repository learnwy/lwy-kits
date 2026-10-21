// Rejected fixture: a hand-styled <fieldset>/<legend> (the no-raw-controls plugin); use the kit's
// rejects: plugin no-raw-controls
// `FieldGroup`, or `PresetChips` for a row of preset buttons.
export function Flags({ children }: { children: string }) {
  return (
    <fieldset className="m-0 min-w-0 border-0 p-0">
      <legend className="sr-only">Flags</legend>
      {children}
    </fieldset>
  );
}
