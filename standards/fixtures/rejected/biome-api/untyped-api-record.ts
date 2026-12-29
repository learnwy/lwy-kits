// Rejected fixture: untyped `<Record<string, unknown>>` on a resource read (no-untyped-api-call).
// rejects: plugin no-untyped-api-call
declare function useResource<T>(path: string): { data: T | null };

export function readBag(): { data: Record<string, unknown> | null } {
  return useResource<Record<string, unknown>>('/api/status');
}
