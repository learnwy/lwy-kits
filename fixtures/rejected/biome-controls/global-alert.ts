// Rejected fixture: the global alert dialog through `globalThis` (the no-raw-controls plugin);
// rejects: plugin no-raw-controls
// report through `useToast` or a `Notice`.
export function reportSaved(): void {
  globalThis.alert('Saved');
}
