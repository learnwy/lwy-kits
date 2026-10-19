// Rejected fixture: a raw storage write through `window` (the no-raw-local-storage plugin).
// rejects: plugin no-raw-local-storage
export function saveFilters(value: string): void {
  window.localStorage.setItem('app-filters', value);
}
