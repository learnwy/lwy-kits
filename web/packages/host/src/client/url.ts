/** Primitive value accepted by {@link withQuery}. `null`, `undefined`, and `''` are omitted. */
export type QueryValue = string | number | boolean | null | undefined;

/** Structured URL query-parameter map accepted by {@link withQuery}. */
export type Query = Record<string, QueryValue | readonly QueryValue[]>;

/**
 * Serializes `query` onto `path` using `URLSearchParams`, preserving any existing query parameters
 * and trailing `#fragment`. Keys whose values are `undefined`, `null`, or `''` are omitted so
 * optional filters never emit `?cursor=undefined` or empty trailing separators.
 */
export function withQuery(path: string, query?: Query | URLSearchParams): string {
  if (!query) return path;
  let suffix: string;
  if (query instanceof URLSearchParams) {
    suffix = query.toString();
  } else {
    const params = new URLSearchParams();
    for (const [key, value] of Object.entries(query)) {
      const items: readonly QueryValue[] = Array.isArray(value) ? value : [value];
      for (const item of items) {
        if (item !== undefined && item !== null && item !== '') {
          params.append(key, String(item));
        }
      }
    }
    suffix = params.toString();
  }
  if (!suffix) return path;
  const hashAt = path.indexOf('#');
  const resource = hashAt < 0 ? path : path.slice(0, hashAt);
  const fragment = hashAt < 0 ? '' : path.slice(hashAt);
  let joiner = '?';
  if (resource.includes('?')) {
    joiner = resource.endsWith('?') || resource.endsWith('&') ? '' : '&';
  }
  return `${resource}${joiner}${suffix}${fragment}`;
}

/**
 * Substitutes `:param` segments in a route template with URI-encoded values, for example
 * `endpointPath('/api/items/:id', { id })`.
 */
export function endpointPath(template: string, values: Record<string, string | number>): string {
  return template.replace(/:([A-Za-z][A-Za-z0-9_]*)/g, (_, name: string) =>
    encodeURIComponent(String(values[name] ?? '')),
  );
}
