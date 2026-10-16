// Rejected fixture: a raw storage write through `window` (the no-raw-local-storage plugin).
export function saveFilters(value: string): void {
  window.localStorage.setItem('app-filters', value);
}
