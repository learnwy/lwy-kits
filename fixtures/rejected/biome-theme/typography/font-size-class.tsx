// Rejected fixture: an arbitrary font-size class (the no-raw-font-size plugin); use the scale.
// rejects: plugin no-raw-font-size
export function Caption() {
  return <small className="text-[11px] text-muted">caption</small>;
}
