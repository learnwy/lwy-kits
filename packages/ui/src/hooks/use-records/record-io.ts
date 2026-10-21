import type { Outcome } from '#ui/outcome';
import {
  type ApiRequest,
  asDaemonRequestError,
  requestJson,
  sendJson,
} from '#ui/hooks/use-resource';
import type { RecordUpdate } from './types';

/** The stored document at `path` (a record route), or `null` when there is none (`not_found`). */
export async function readRecord(
  api: ApiRequest,
  path: string,
  signal: AbortSignal,
): Promise<unknown | null> {
  try {
    return await requestJson<unknown>(api, path, { signal });
  } catch (error) {
    if (asDaemonRequestError(error).daemon.code === 'not_found') return null;
    throw error;
  }
}

/**
 * Stores `document` at `path` (a record route), or deletes the record when it is `null`. The
 * route's answer (204) is the success. A write that got no answer at all (`check: 'network'`)
 * may still have happened, so only then is it reconciled by reading the record back: the same
 * document (compared as JSON text) or, for a delete, no record counts as done. Any other
 * failure, an abort, or a read-back that cannot settle it rejects with the write's own failure.
 */
export async function writeRecord(
  api: ApiRequest,
  path: string,
  document: unknown | null,
  signal: AbortSignal,
): Promise<void> {
  try {
    await (document === null
      ? sendJson<void>(api, 'DELETE', path, undefined, { signal })
      : sendJson<void>(api, 'PUT', path, document, { signal }));
  } catch (error) {
    if (signal.aborted || asDaemonRequestError(error).daemon.check !== 'network') throw error;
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
 */
export async function updateRecord<T, R>(
  api: ApiRequest,
  path: string,
  parse: (document: unknown) => Outcome<T>,
  change: (current: T | null) => RecordUpdate<R>,
  signal: AbortSignal,
): Promise<R> {
  const stored = await readRecord(api, path, signal);
  let current: T | null = null;
  if (stored !== null) {
    const parsed = parse(stored);
    if (!parsed.ok) throw new Error(`the stored record cannot be read: ${parsed.error}`);
    current = parsed.value;
  }
  const next = change(current);
  await writeRecord(api, path, next.document, signal);
  return next.result;
}
