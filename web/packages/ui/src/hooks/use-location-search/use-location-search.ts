import { useCallback, useMemo, useSyncExternalStore } from 'react';
import type { SearchParamsAdapter } from './types';

/** Dispatched on `window` after this hook writes the query, since `history` writes fire nothing. */
const LOCATION_SEARCH_EVENT = 'lwy:location-search';

function subscribe(listener: () => void) {
  window.addEventListener('popstate', listener);
  window.addEventListener(LOCATION_SEARCH_EVENT, listener);
  return () => {
    window.removeEventListener('popstate', listener);
    window.removeEventListener(LOCATION_SEARCH_EVENT, listener);
  };
}

const currentSearch = () => window.location.search;
const serverSearch = () => '';

/**
 * The document's own query string as a `SearchParamsAdapter`, for a page without a router.
 * Writes go through `history.replaceState` or `pushState` (keeping the path and hash), and every
 * mounted reader rerenders, including after back and forward. A page under a router passes the
 * router's adapter instead: a router does not observe history writes made around it.
 */
export function useLocationSearch(): SearchParamsAdapter {
  const search = useSyncExternalStore(subscribe, currentSearch, serverSearch);
  const params = useMemo(() => new URLSearchParams(search), [search]);
  const set = useCallback((next: URLSearchParams, { replace }: { replace: boolean }) => {
    const query = next.toString();
    const { pathname, hash } = window.location;
    // biome-ignore lint/plugin: @learnwy/ui/standalone location adapter must not import @learnwy/host
    const url = `${pathname}${query ? `?${query}` : ''}${hash}`;
    if (replace) window.history.replaceState(window.history.state, '', url);
    else window.history.pushState(window.history.state, '', url);
    window.dispatchEvent(new Event(LOCATION_SEARCH_EVENT));
  }, []);
  return useMemo(() => ({ params, set }), [params, set]);
}
