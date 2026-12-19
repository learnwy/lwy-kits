import {
  DaemonRequestError,
  isOptimisticConflictError,
  isTransientOfflineError,
  type DaemonError,
} from '@learnwy/host';

export { isOptimisticConflictError, isTransientOfflineError };

/** The daemon's stable `check` marker for an optimistic-concurrency mismatch. */
export const IF_MATCH_CHECK = 'if-match' as const;

/** Whether a daemon failure is the records route's stale-ETag refusal (HTTP 409, `check: if-match`). */
export function isIfMatchConflict(daemon: Pick<DaemonError, 'code' | 'check'>): boolean {
  return daemon.code === 'conflict' && daemon.check === IF_MATCH_CHECK;
}

/**
 * A stale optimistic-concurrency write: the `If-Match` validator the caller sent no longer matches
 * the stored bytes, so the daemon refused the PUT with HTTP 409 (`code: 'conflict'`,
 * `check: 'if-match'`) and did not write. It is a {@link DaemonRequestError}, so existing code
 * that branches on `.daemon` keeps working; callers that implement read-merge-retry branch on
 * {@link isRecordConflictError}.
 *
 * `expectedEtag` is the validator that was sent (the ETag the caller believed current); it is the
 * stale value, not the server's current one. The caller re-reads to obtain the fresh ETag.
 */
export class RecordConflictError extends DaemonRequestError {
  /** Stable machine code, `'conflict'`, for callers that branch without importing the class. */
  readonly code: 'conflict' = 'conflict';
  /** The precondition class, `'if-match'`. */
  readonly check: typeof IF_MATCH_CHECK = IF_MATCH_CHECK;
  /** The quoted strong ETag (or `*`) the write sent; `null` when none was attached. */
  readonly expectedEtag: string | null;

  constructor(daemon: DaemonError, expectedEtag: string | null) {
    super(daemon);
    this.name = 'RecordConflictError';
    this.expectedEtag = expectedEtag;
  }
}

/**
 * Whether `error` is a {@link RecordConflictError}. The name check keeps this working when a
 * second copy of `@learnwy/ui` (or `@learnwy/host`) owns the class, mirroring
 * `asDaemonRequestError`.
 */
export function isRecordConflictError(error: unknown): error is RecordConflictError {
  if (error instanceof RecordConflictError) return true;
  return (
    error instanceof Error &&
    error.name === 'RecordConflictError' &&
    'daemon' in error &&
    typeof (error as { daemon?: unknown }).daemon === 'object'
  );
}
