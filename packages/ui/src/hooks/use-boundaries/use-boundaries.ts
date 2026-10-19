// useBoundaryList / useBoundaries — the mounted boundaries from /api/boundaries ({id, edition} for
// EVERY config boundary, incl. ones without a service like `self`). Powers the in-page
// BoundaryPicker so pages can switch which boundary's data they show.
//
// Every consumer in a document shares one read per API session token: the request goes through
// the session adapter (so under a native host it travels through the host), and a token change
// starts a fresh read that shows the previous list until it settles.
import { useCallback, useEffect, useSyncExternalStore } from 'react';
import { useApi, useApiSession } from '#ui/hooks/use-api';
import { BoundaryDirectory } from './boundary-directory';
import type { BoundaryList, BoundaryRef } from './types';

let shared: { token: string; directory: BoundaryDirectory } | undefined;

function directoryFor(token: string, request: (path: string) => Promise<Response>) {
  if (shared?.token !== token) {
    const placeholder = shared?.directory.snapshot().boundaries;
    shared = {
      token,
      directory: new BoundaryDirectory(() => request('/api/boundaries'), placeholder),
    };
  }
  return shared.directory;
}

/**
 * The boundary list with its status. A caller that picks a default boundary from the list waits
 * for `status !== 'loading'`; on `error` the list is the base-only (or last known) fallback.
 */
export function useBoundaryList(): BoundaryList {
  const { token } = useApiSession();
  const request = useApi('base');
  const directory = directoryFor(token, request);
  const list = useSyncExternalStore(directory.subscribe, directory.snapshot, directory.snapshot);
  useEffect(() => directory.ensure(), [directory]);
  return list;
}

/**
 * Reads the boundary list again after a failure, for a Retry control beside an `error` list.
 * Every consumer of the document's list sees the new read.
 */
export function useBoundaryRetry(): () => void {
  const { token } = useApiSession();
  const request = useApi('base');
  const directory = directoryFor(token, request);
  return useCallback(() => directory.retry(), [directory]);
}

/**
 * The boundary list alone, for listing; it starts as the base-only placeholder. To choose which
 * boundary a page shows, use `useBoundaryChoice`: a choice made from this list before it settles
 * starts on the placeholder.
 */
export function useBoundaries(): BoundaryRef[] {
  return useBoundaryList().boundaries;
}
