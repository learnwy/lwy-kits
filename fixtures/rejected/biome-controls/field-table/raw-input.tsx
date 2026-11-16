// Rejected fixture: a raw text <input> (the no-raw-controls plugin); use the kit's `TextInput`.
// rejects: plugin no-raw-controls
export function Name({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <input aria-label="Name" value={value} onChange={(event) => onChange(event.target.value)} />
  );
}
