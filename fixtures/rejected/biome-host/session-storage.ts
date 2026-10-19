// Rejected fixture: raw session storage through `globalThis` (the no-raw-local-storage plugin).
// rejects: plugin no-raw-local-storage
export function clearDraft(): void {
  globalThis.sessionStorage.removeItem('app-draft');
}
