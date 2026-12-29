import { createContext } from 'react';

/**
 * A store that keeps a page's values for it instead of `localStorage`: a host's per-extension
 * store (`/api/ext/<id>/store/<key>`), for a same-tree plugin or a page framed by a host.
 * Keys are the same strings a top-level open keeps in `localStorage`.
 */
export interface PageStore {
  get(key: string): Promise<unknown>;
  set(key: string, value: unknown): Promise<void>;
  delete(key: string): Promise<void>;
}

/**
 * The store `useLocalStorageValue` keeps values in. Without a provider it is `undefined` and
 * values stay in `localStorage`, so a page with no lwy host needs nothing; a host-aware root
 * (`HostStoreProvider` or `PluginRuntimeProvider`) provides the host's store.
 */
export const PageStoreContext = createContext<PageStore | undefined>(undefined);
