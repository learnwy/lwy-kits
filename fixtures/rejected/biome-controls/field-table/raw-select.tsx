// Rejected fixture: a raw <select> (the no-raw-controls plugin); use the kit's `Select`.
// rejects: plugin no-raw-controls
export function Mode({ value }: { value: string }) {
  return (
    <select aria-label="Mode" value={value} disabled>
      <option value="a">A</option>
    </select>
  );
}
