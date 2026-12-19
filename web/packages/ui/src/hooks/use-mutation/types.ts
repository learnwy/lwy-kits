import type { DaemonRequestError } from '@learnwy/host';
import type { ResourceMatch } from '#ui/hooks/use-resource';

/** What became of one `run`. `cancelled` means a newer run or unmounting superseded it. */
export type MutationOutcome<R> =
  | { status: 'ok'; result: R }
  | { status: 'failed'; error: DaemonRequestError }
  | { status: 'cancelled' };

export interface MutationOptions<I, R> {
  /** The session to send through; `base` when absent. */
  boundary?: string;
  /** Reads to refetch after a success: fixed matches, or matches chosen from the result. */
  invalidates?: ResourceMatch[] | ((result: R, input: I) => ResourceMatch[]);
}

export interface Mutation<I, R> {
  run(input: I): Promise<MutationOutcome<R>>;
  /** Cancel a run in flight and clear the last outcome. */
  reset(): void;
  busy: boolean;
  /** The last run succeeded. */
  ok: boolean;
  /** The last successful run's result. */
  result: R | undefined;
  /** The last run's failure, typed; branch on `error.daemon.code`. */
  error: DaemonRequestError | null;
  /** The failure's sentence in the page's language, or `null`. */
  message: string | null;
}
