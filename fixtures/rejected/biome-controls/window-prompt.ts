// Rejected fixture: the global prompt dialog (the no-raw-controls plugin); use `useConfirm`.
export function askName(): string | null {
  return window.prompt('Name', 'untitled');
}
