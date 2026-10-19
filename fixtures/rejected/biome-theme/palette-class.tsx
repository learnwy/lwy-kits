// Rejected fixture: a Tailwind palette colour class (the no-raw-colour plugin); use a token class.
// rejects: plugin no-raw-colour
export function Badge() {
  return <span className="rounded bg-red-500 px-2">failed</span>;
}
