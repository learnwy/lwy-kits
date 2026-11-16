// Rejected fixture: the global confirm dialog (the no-raw-controls plugin); use `useConfirm`.
// rejects: plugin no-raw-controls
export function shouldDiscard(): boolean {
  return window.confirm('Discard unsaved changes?');
}
