// Rejected fixture: hand-assembled `?${params}` template string (the no-manual-query-string plugin).
// rejects: plugin no-manual-query-string
export function itemListWithParams(path: string, params: URLSearchParams): string {
  return `${path}?${params}`;
}
