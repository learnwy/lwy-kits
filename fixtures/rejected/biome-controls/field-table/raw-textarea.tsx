// Rejected fixture: a raw <textarea> (the no-raw-controls plugin); use the kit's `TextArea`.
// rejects: plugin no-raw-controls
export function Notes({ value }: { value: string }) {
  return <textarea aria-label="Notes" value={value} readOnly />;
}
