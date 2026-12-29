import { useEffect, useRef, useState } from 'react';
import type { DaemonError, RecordListing } from '@learnwy/host';
import type { Outcome } from '#ui/outcome';
import { useApi } from '#ui/hooks/use-api';
import {
  asDaemonRequestError,
  requestJson,
  useRequestFailureMessage,
  useResource,
} from '#ui/hooks/use-resource';
import { recordsPath, recordsProblem } from './records-path';
import type { RecordCollection, RecordItem, RecordsScope } from './types';

interface ReadState<T> {
  /** The collection route these entries were read from. */
  path: string | null;
  /** The listing these entries were read for. */
  listing: RecordListing | null;
  entries: RecordItem<T>[];
  failure: DaemonError | null;
}

/**
 * Reads a record collection: the listing, then each listed record, parsed with `parse`. A record
 * is read again only when its modification time changes (kept in memory by path, key, and time),
 * so a refetch after a write reads only what changed. The records last read stay shown while a
 * refetch runs or fails. `null` asks nothing (`standalone`). Nothing is kept in browser storage.
 *
 * `parse` is read at each read, never a reason to read again; pass a module-level function.
 */
export function useRecordCollection<T>(
  scope: RecordsScope | null,
  parse: (document: unknown) => Outcome<T>,
): RecordCollection<T> {
  const path = scope === null ? null : recordsPath(scope);
  const listing = useResource<RecordListing>(path);
  const api = useApi();
  const describe = useRequestFailureMessage();
  const parseRef = useRef(parse);
  parseRef.current = parse;
  const cache = useRef(new Map<string, RecordItem<T>>());
  const [read, setRead] = useState<ReadState<T>>({
    path: null,
    listing: null,
    entries: [],
    failure: null,
  });

  const data = listing.data;
  useEffect(() => {
    if (!data || path === null) return;
    const controller = new AbortController();
    const readOne = async (key: string, modified: number | null): Promise<RecordItem<T>> => {
      const id = `${path}/${key}@${modified}`;
      const kept = cache.current.get(id);
      if (kept) return kept;
      // biome-ignore lint/plugin: /api/records returns caller-parsed JSON validated immediately by parse()
      const document = await requestJson<unknown>(api, `${path}/${encodeURIComponent(key)}`, {
        signal: controller.signal,
      });
      const parsed = parseRef.current(document);
      const item: RecordItem<T> = parsed.ok
        ? { key, modified, value: parsed.value, problem: null }
        : { key, modified, value: null, problem: parsed.error };
      cache.current.set(id, item);
      return item;
    };
    Promise.all(data.entries.map((e) => readOne(e.key, e.modified_ms))).then(
      (entries) => {
        if (!controller.signal.aborted) setRead({ path, listing: data, entries, failure: null });
      },
      (error: unknown) => {
        if (controller.signal.aborted) return;
        const failure = asDaemonRequestError(error).daemon;
        setRead((previous) => ({
          path,
          listing: data,
          entries: previous.path === path ? previous.entries : [],
          failure,
        }));
      },
    );
    return () => controller.abort();
  }, [data, api, path]);

  if (path === null) {
    return {
      status: 'standalone',
      entries: [],
      truncated: false,
      problem: 'standalone',
      message: null,
      refetch: listing.refetch,
    };
  }
  // Entries read from another collection (the scope changed) are not this one's.
  const own = read.path === path;
  const readFailure = own && read.listing === data ? read.failure : null;
  const failure = listing.failure ?? readFailure;
  const settled = own && read.listing !== null && read.failure === null;
  const problem = failure ? recordsProblem(failure) : null;
  return {
    status: settled ? 'ready' : failure ? 'failed' : 'loading',
    entries: own ? read.entries : [],
    truncated: data?.truncated ?? false,
    problem,
    message: failure && problem === 'other' ? describe(failure) : null,
    refetch: listing.refetch,
  };
}
