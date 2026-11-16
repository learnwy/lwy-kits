// Rejected fixture: a raw <button> (the no-raw-controls plugin); use the kit's `Button`.
// rejects: plugin no-raw-controls
export function Save({ onSave }: { onSave: () => void }) {
  return (
    <button type="button" onClick={onSave}>
      Save
    </button>
  );
}
