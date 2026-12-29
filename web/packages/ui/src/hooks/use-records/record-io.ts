import type { Outcome } from '#ui/outcome';
import {
  type ApiRequest,
  asDaemonRequestError,
  requestJsonDetailed,
  sendJson,
} from '#ui/hooks/use-resource';
import { isIfMatchConflict, RecordConflictError } from './record-conflict';
import type { RecordUpdate } from './types';

/** The stored document at `path` (a record route), or `null` when there is none (`not_found`). */
export async function readRecord(
  api: ApiRequest,
  path: string,
  signal: AbortSignal,
): Promise<unknown | null> {
  return (await readRecordWithEtag(api, path, signal)).value;
}

/** A record read together with its strong validators. */
export interface RecordWithEtag {
  /** The parsed body, or `null` when there is no record yet (`not_found`). */
  value: unknown | null;
  /**
   * The raw `ETag` response header (the quoted strong SHA-256 validator, e.g. `"ab12…"`), or
   * `null` when the route sent none (an absent record). Round-trip it verbatim as `If-Match`.
   */
  etag: string | null;
}

/**
 * Reads the record at `path` and returns both the body and the response's `ETag`. A missing
 * record resolves `{ value: null, etag: null }`; every other refusal throws as
 * {@link readRecord} does. The ETag is opaque to this layer: callers send it back unchanged.
 */
export async function readRecordWithEtag(
  api: ApiRequest,
  path: string,
  signal: AbortSignal,
): Promise<RecordWithEtag> {
  try {
    // biome-ignore lint/plugin: /api/records returns caller-parsed JSON validated immediately by parse()
    const { data, response } = await requestJsonDetailed<unknown>(api, path, { signal });
    return { value: data ?? null, etag: response.headers.get('ETag') };
  } catch (error) {
    if (asDaemonRequestError(error).daemon.code === 'not_found') return { value: null, etag: null };
    throw error;
  }
}

/** Optimistic-concurrency preconditions for a record write. */
export interface RecordWritePrecondition {
  /**
   * A validator from a prior {@link readRecordWithEtag} (`response.headers.get('ETag')`), sent
   * verbatim as `If-Match`, or `'*'` to create-or-replace. When the current bytes no longer match,
   * the daemon answers 409 `check: 'if-match'` and {@link writeRecord} throws
   * {@link RecordConflictError} without writing.
   */
  ifMatch?: string | null;
}

function ifMatchHeader(precondition?: RecordWritePrecondition): string | null {
  const tag = precondition?.ifMatch;
  return typeof tag === 'string' && tag.length > 0 ? tag : null;
}

/**
 * Stores `document` at `path` (a record route), or deletes the record when it is `null`. The
 * route's answer (204) is the success. A write that got no answer at all (`check: 'network'`)
 * may still have happened, so only then is it reconciled by reading the record back: the same
 * document (compared as JSON text) or, for a delete, no record counts as done. Any other
 * failure, an abort, or a read-back that cannot settle it rejects with the write's own failure.
 *
 * With a {@link RecordWritePrecondition} the write is compare-and-swap: an `if-match` 409 becomes
 * {@link RecordConflictError}, and a network failure is not reconciled here, because the caller's
 * read-merge-retry loop owns the fresh read. Without a precondition the legacy unconditional
 * overwrite and its read-back reconciliation are unchanged.
 */
export async function writeRecord(
  api: ApiRequest,
  path: string,
  document: unknown | null,
  signal: AbortSignal,
  precondition?: RecordWritePrecondition,
): Promise<void> {
  const ifMatch = ifMatchHeader(precondition);
  const headers = ifMatch ? { 'If-Match': ifMatch } : undefined;
  try {
    await (document === null
      ? sendJson<void>(api, 'DELETE', path, undefined, { signal, headers })
      : sendJson<void>(api, 'PUT', path, document, { signal, headers }));
  } catch (error) {
    const daemonError = asDaemonRequestError(error);
    if (isIfMatchConflict(daemonError.daemon)) {
      throw new RecordConflictError(daemonError.daemon, ifMatch);
    }
    // A CAS write's caller re-reads and merges itself; never blind-reconcile a preconditioned
    // write, and never turn a non-network refusal into a read-back.
    if (ifMatch !== null) throw error;
    if (signal.aborted || daemonError.daemon.check !== 'network') throw error;
    const stored = await readRecord(api, path, signal).catch(() => {
      throw error;
    });
    const done =
      document === null
        ? stored === null
        : stored !== null && JSON.stringify(stored) === JSON.stringify(document);
    if (!done) throw error;
  }
}

/**
 * Reads the record at `path` fresh, parses it, lets `change` build the next document from it
 * (`null` when there is no record yet), and stores that with {@link writeRecord}'s reconcile
 * rule. A stored document that does not parse is never overwritten: it may hold another
 * writer's data, so the update rejects before anything is sent.
 *
 * `precondition.ifMatch` is forwarded to the write as `If-Match`; on a stale validator the write
 * throws {@link RecordConflictError} for the caller to re-read, merge, and retry.
 */
export async function updateRecord<T, R>(
  api: ApiRequest,
  path: string,
  parse: (document: unknown) => Outcome<T>,
  change: (current: T | null) => RecordUpdate<R>,
  signal: AbortSignal,
  precondition?: RecordWritePrecondition,
): Promise<R> {
  const stored = await readRecord(api, path, signal);
  let current: T | null = null;
  if (stored !== null) {
    const parsed = parse(stored);
    if (!parsed.ok) throw new Error(`the stored record cannot be read: ${parsed.error}`);
    current = parsed.value;
  }
  const next = change(current);
  await writeRecord(api, path, next.document, signal, precondition);
  return next.result;
}
