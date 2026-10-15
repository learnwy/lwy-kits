// Rejected fixture: the global confirm dialog (the no-raw-controls plugin); use `useConfirm`.
export function shouldDiscard(): boolean {
  return window.confirm('Discard unsaved changes?');
}
