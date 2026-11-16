// Rejected fixture: an arbitrary colour class (the no-raw-colour plugin); use a token class.
// rejects: plugin no-raw-colour
export function Swatch() {
  return <span className="bg-[#0af] p-1">swatch</span>;
}
