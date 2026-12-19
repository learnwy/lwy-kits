import type { DaemonError } from '@learnwy/host';
import type { RecordsProblem, RecordsScope } from './types';

/** The records route's root. */
export const RECORDS_ROOT = '/api/records';

/** The route's name rule for a boundary, a collection, and a key. */
const NAME = /^(?!\.)[A-Za-z0-9._-]{1,64}$/;

function checked(kind: string, name: string): string {
  if (!NAME.test(name)) {
    throw new RangeError(
      `invalid record ${kind}: use 1 to 64 of A-Z a-z 0-9 - _ . not starting with a dot`,
    );
  }
  return encodeURIComponent(name);
}

/**
 * The route of a collection (`/api/records/<boundary>/<collection>`), or of one record in it
 * when `key` is given. Every segment follows the route's name rule (`[A-Za-z0-9._-]{1,64}`, not
 * starting with `.`); any other name throws a `RangeError`, since the daemon would refuse it.
 */
export function recordsPath(scope: RecordsScope, key?: string): string {
  const collection = `${RECORDS_ROOT}/${checked('boundary', scope.boundary)}/${checked(
    'collection',
    scope.collection,
  )}`;
  return key === undefined ? collection : `${collection}/${checked('key', key)}`;
}

/**
 * A records route failure in a page's terms. No answer (`check: 'network'`) is `offline`; the
 * route answers `conflict` only for a boundary without a data plane.
 */
export function recordsProblem(failure: Pick<DaemonError, 'code' | 'check'>): RecordsProblem {
  if (failure.check === 'network') return 'offline';
  switch (failure.code) {
    case 'conflict':
      return 'no-data-plane';
    case 'forbidden':
      return 'forbidden';
    case 'payload_too_large':
      return 'too-large';
    default:
      return 'other';
  }
}

/**
 * Whether trying again can help with `problem`: not for a page without a daemon, and not for a
 * document over the size limit (the same document is refused again).
 */
export function canRetry(problem: RecordsProblem): boolean {
  return problem !== 'standalone' && problem !== 'too-large';
}
