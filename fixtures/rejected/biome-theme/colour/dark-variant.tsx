// Rejected fixture: the `dark:` variant (the no-raw-colour plugin); the theme switches by tokens.
// rejects: plugin no-raw-colour
export function Panel() {
  return <div className="bg-panel dark:bg-panel-2">panel</div>;
}
