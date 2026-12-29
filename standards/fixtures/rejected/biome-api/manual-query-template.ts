// Rejected fixture: hand-interpolated URL query string (the no-manual-query-string plugin).
// rejects: plugin no-manual-query-string
export function itemSearchPath(query: string, limit: number): string {
  return `/api/items?q=${encodeURIComponent(query)}&limit=${limit}`;
}
