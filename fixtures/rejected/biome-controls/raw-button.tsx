// Rejected fixture: a raw <button> (the no-raw-controls plugin); use the kit's `Button`.
export function Save({ onSave }: { onSave: () => void }) {
  return (
    <button type="button" onClick={onSave}>
      Save
    </button>
  );
}
