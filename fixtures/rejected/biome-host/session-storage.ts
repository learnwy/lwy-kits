// Rejected fixture: raw session storage through `globalThis` (the no-raw-local-storage plugin).
export function clearDraft(): void {
  globalThis.sessionStorage.removeItem('app-draft');
}
