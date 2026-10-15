import { useCallback, useEffect, useState } from 'react';
import type { DaemonError } from '@lwy/host';
import { useApi } from '../use-api';
import { asDaemonRequestError, requestJson } from './daemon-request';
import { useRequestFailureMessage } from './request-failure';
import { resourceRegistry } from './resource-registry';
import { useResourceTiming } from './resource-timing';

/** A daemon read as a page renders it. */
export interface Resource<T> {
  /** The last successful answer; kept while a refetch runs, cleared when the path changes. */
  data: T | null;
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
  failure: DaemonError | null;
  loading: boolean;
  request: unknown;
  path: string | null;
}

/**
 * Reads `path` (a daemon JSON route, through the session of `boundary`) and keeps the answer
 * for the page. `null` reads nothing. A newer path, a refetch, or unmounting aborts the read in
 * flight, so only the latest answer is published. Each read reports to the nearest
 * `ResourceTimingProvider`, and the read refetches when `invalidate` selects its path.
 */
export function useResource<T>(path: string | null, boundary = 'base'): Resource<T> {
  const api = useApi(boundary);
  const describe = useRequestFailureMessage();
  const timing = useResourceTiming();
  const [revision, setRevision] = useState(0);
  const refetch = useCallback(() => setRevision((value) => value + 1), []);
  const [state, setState] = useState<ReadState<T>>({
    data: null,
    failure: null,
    loading: path !== null,
    request: api,
    path,
  });

  useEffect(() => {
    if (path === null) return;
    return resourceRegistry.register({ path, refetch });
  }, [path, refetch]);

  // `revision` is a trigger: a refetch runs this effect again for the same path.
  // biome-ignore lint/correctness/useExhaustiveDependencies: revision re-runs the read
  useEffect(() => {
    if (path === null) return;
    const controller = new AbortController();
    const finish = timing?.begin();
    setState((previous) =>
      previous.request === api && previous.path === path
        ? { ...previous, loading: true }
        : { data: null, failure: null, loading: true, request: api, path },
    );
    const publish = (data: T | null, failure: DaemonError | null) => {
      finish?.(failure ? 'failed' : 'ok');
      if (controller.signal.aborted) return;
      setState((previous) => ({
        data: failure ? previous.data : data,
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
  }, [api, path, timing, revision]);

  if (state.request !== api || state.path !== path)
    return { data: null, error: null, failure: null, loading: path !== null, refetch };
  const failure = state.failure;
  return {
    data: state.data,
    error: failure ? describe(failure) : null,
    failure,
    loading: state.loading,
    refetch,
  };
}
