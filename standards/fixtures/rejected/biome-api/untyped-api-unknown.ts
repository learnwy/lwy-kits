// Rejected fixture: untyped `<unknown>` on an API call (the no-untyped-api-call plugin).
// rejects: plugin no-untyped-api-call
export interface ApiClient {
  get<T>(path: string): Promise<T>;
}

export function loadUntypedItems(api: ApiClient): Promise<unknown> {
  return api.get<unknown>('/api/items');
}
