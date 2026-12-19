import { useCallback, useEffect, useState } from 'react';
import type { DaemonError } from '@learnwy/host';
import { useApi, useApiSession } from '#ui/hooks/use-api';
import { asDaemonRequestError, requestJson } from './daemon-request';
import { useRequestFailureMessage } from './request-failure';
import { resourceCache } from './resource-cache';
import { resourceRegistry } from './resource-registry';
import { useResourceTiming } from './resource-timing';

/** A daemon read as a page renders it. */
export interface Resource<T> {
  /**
   * The last successful answer; kept while a refetch runs. A new path starts from the answer
   * this document last had for it (see `stale`), else `null`.
   */
  data: T | null;
  /**
   * `data` is not the latest read's answer: it came from the cache while the read runs, or the
   * latest read failed and the earlier answer stays. Show it; say it may be out of date where
   * that matters.
   */
  stale: boolean;
  /** The failure's sentence in the page's language, or `null`. */
  error: string | null;
  /** The failure itself, for code that branches on it (`failure.code === 'not_found'`). */
  failure: DaemonError | null;
  /** A read for the current path is in flight. */
  loading: boolean;
  /** Read the path again; `invalidate` does the same from anywhere in the document. */
  refetch(): void;
}

interface ReadState<T> {
  data: T | null;
  stale: boolean;
  failure: DaemonError | null;
  loading: boolean;
  request: unknown;
  path: string | null;
}

/** The state a read of `path` starts from: the cached answer when there is one. */
function initialState<T>(
  token: string,
  boundary: string,
  path: string | null,
  request: unknown,
): ReadState<T> {
  const cached = path === null ? undefined : resourceCache.get(token, boundary, path);
  return {
    data: cached === undefined ? null : (cached as T | null),
    stale: cached !== undefined,
    failure: null,
    loading: path !== null,
    request,
    path,
  };
}

/**
 * Reads `path` (a daemon JSON route, through the session of `boundary`) and keeps the answer
 * for the page. `null` reads nothing. A newer path, a refetch, or unmounting aborts the read in
 * flight, so only the latest answer is published. Each read reports to the nearest
 * `ResourceTimingProvider`, and the read refetches when `invalidate` selects its path.
 *
 * Every answer is kept in the document's in-memory `resourceCache` under the session's token,
 * the boundary, and the path. A read of a path the cache holds shows that answer at once
 * (`stale: true`, `loading: true`) and reads again in the background; the new answer replaces
 * it, and a failed read keeps it and sets `failure`. Nothing is written to browser storage: a
 * reload or a token change empties the cache.
 */
export function useResource<T>(path: string | null, boundary = 'base'): Resource<T> {
  const api = useApi(boundary);
  const { token } = useApiSession();
  const describe = useRequestFailureMessage();
  const timing = useResourceTiming();
  const [revision, setRevision] = useState(0);
  const refetch = useCallback(() => setRevision((value) => value + 1), []);
  const [state, setState] = useState<ReadState<T>>(() =>
    initialState<T>(token, boundary, path, api),
  );

  useEffect(() => {
    if (path === null) return;
    return resourceRegistry.register({ path, refetch });
  }, [path, refetch]);

  // Automatically revalidate failed resources when connectivity returns or the tab becomes visible.
  useEffect(() => {
    if (path === null || state.failure === null) return;
    const onOnline = () => refetch();
    const onVisibility = () => {
      if (typeof document !== 'undefined' && document.visibilityState === 'visible') {
        refetch();
      }
    };
    if (typeof window !== 'undefined' && typeof window.addEventListener === 'function') {
      window.addEventListener('online', onOnline);
    }
    if (typeof document !== 'undefined' && typeof document.addEventListener === 'function') {
      document.addEventListener('visibilitychange', onVisibility);
    }
    return () => {
      if (typeof window !== 'undefined' && typeof window.removeEventListener === 'function') {
        window.removeEventListener('online', onOnline);
      }
      if (typeof document !== 'undefined' && typeof document.removeEventListener === 'function') {
        document.removeEventListener('visibilitychange', onVisibility);
      }
    };
  }, [path, state.failure, refetch]);

  // `revision` is a trigger: a refetch runs this effect again for the same path.
  // biome-ignore lint/correctness/useExhaustiveDependencies: revision re-runs the read
  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    const finish = timing?.begin();
    setState((previous) =>
      previous.request === api && previous.path === path
        ? { ...previous, loading: true }
        : initialState<T>(token, boundary, path, api),
    );
    const publish = (data: T | null, failure: DaemonError | null) => {
      finish?.(failure ? 'failed' : 'ok');
      if (controller.signal.aborted) return;
      if (!failure) resourceCache.set(token, boundary, path, data);
      setState((previous) => ({
        data: failure ? previous.data : data,
        stale: failure ? previous.data !== null : false,
        failure,
        loading: false,
        request: api,
        path,
      }));
    };
    requestJson<T>(api, path, { signal: controller.signal }).then(
      (data) => publish(data ?? null, null),
      (error: unknown) => {
        if (controller.signal.aborted) return;
        publish(null, asDaemonRequestError(error).daemon);
      },
    );
    return () => {
      controller.abort();
      finish?.('aborted');
    };
  }, [api, token, boundary, path, timing, revision]);

  if (state.request !== api || state.path !== path) {
    // The first render after the path or session changed, before the effect runs.
    const next = initialState<T>(token, boundary, path, api);
    return {
      data: next.data,
      stale: next.stale,
      error: null,
      failure: null,
      loading: next.loading,
      refetch,
    };
  }
  const failure = state.failure;
  return {
    data: state.data,
    stale: state.stale,
    error: failure ? describe(failure) : null,
    failure,
    loading: state.loading,
    refetch,
  };
}
