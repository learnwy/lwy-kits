// Allowed API contract forms: structured query serialization via `withQuery`, typed wire DTOs on
// `requestJson<T>` and client methods, and non-URL templates containing `?` (regex, XML, ternaries).
export interface ItemRow {
  readonly id: string;
  readonly title: string;
}

export interface TypedClient {
  get<T>(path: string, query?: Record<string, string | number | undefined>): Promise<T>;
}

export function listItemsUrl(
  withQuery: (path: string, query: Record<string, string | number | undefined>) => string,
  cursor?: string,
): string {
  return withQuery('/api/items', { limit: 20, cursor });
}

export function loadItems(client: TypedClient, cursor?: string): Promise<ItemRow[]> {
  return client.get<ItemRow[]>('/api/items', { limit: 20, cursor });
}

export function nonUrlQuestionTemplates(tag: string, source: string, active: boolean): string[] {
  const xml = `<?xml version="1.0"?>\n<${tag}/>`;
  const pattern = `^(?:${source})?$`;
  const classes = `inline-flex ${active ? 'font-medium' : 'font-normal'}`;
  return [xml, pattern, classes];
}
