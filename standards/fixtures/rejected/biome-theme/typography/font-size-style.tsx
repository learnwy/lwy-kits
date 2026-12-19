// Rejected fixture: a literal inline font size (the no-raw-font-size plugin); use the scale.
// rejects: plugin no-raw-font-size
export function Caption() {
  return <small style={{ fontSize: 11 }}>caption</small>;
}
