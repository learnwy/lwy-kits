import { hasNativeHost, isFramed, pageHost } from '@learnwy/host';
import { useState } from 'react';
import { type PageStore, PageStoreContext } from '#ui/hooks/use-local-storage';
import type { HostStoreProviderProps } from './types';

/**
 * The host's per-extension store when this document is framed by a host (the web app frames
 * extension pages sandboxed, where `localStorage` throws), else `undefined`: a top-level open or
 * a native shell's web view keeps `localStorage`. The store admits `[A-Za-z0-9._-]{1,64}` keys.
 */
export function hostStore(): PageStore | undefined {
  if (hasNativeHost() || !isFramed()) return undefined;
  return pageHost()?.store;
}

/**
 * Gives every `useLocalStorageValue` below it the host's store when the document is framed by
 * an lwy host. `ExtensionRoot` mounts it; an entry that can be framed without `ExtensionRoot`
 * wraps its root in it. A page that never runs in an lwy host needs neither.
 */
export function HostStoreProvider({ children }: HostStoreProviderProps) {
  // Read once: the hooks below keep one storage for the document's lifetime.
  const [store] = useState(hostStore);
  return <PageStoreContext.Provider value={store}>{children}</PageStoreContext.Provider>;
}
