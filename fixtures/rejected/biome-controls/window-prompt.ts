// Rejected fixture: the global prompt dialog (the no-raw-controls plugin); use `useConfirm`.
// rejects: plugin no-raw-controls
export function askName(): string | null {
  return window.prompt('Name', 'untitled');
}
