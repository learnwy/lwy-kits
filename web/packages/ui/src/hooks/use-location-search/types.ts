/** How a write to the query string enters the session history. */
export type HistoryMode = 'replace' | 'push';

/**
 * Read and write access to a page's query string. Its shape matches React Router's
 * `useSearchParams()` pair, so a routed page passes `{ params, set: setParams }` directly; a
 * plain page uses `useLocationSearch()`.
 */
export interface SearchParamsAdapter {
  /** The current query parameters. Treat as read-only: write a copy through `set`. */
  params: URLSearchParams;
  /** Writes the whole query string, replacing or adding a history entry. */
  set: (next: URLSearchParams, options: { replace: boolean }) => void;
}
