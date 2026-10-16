// Rejected fixture: a raw storage read (the no-raw-local-storage plugin); use the kit's owner.
export function savedFilters(): string | null {
  return localStorage.getItem('app-filters');
}
