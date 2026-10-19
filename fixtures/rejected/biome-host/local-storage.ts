// Rejected fixture: a raw storage read (the no-raw-local-storage plugin); use the kit's owner.
// rejects: plugin no-raw-local-storage
export function savedFilters(): string | null {
  return localStorage.getItem('app-filters');
}
