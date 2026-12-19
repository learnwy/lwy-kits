import { useCallback, useState } from 'react';
import type { DaemonRequestError } from '@learnwy/host';
import { useApi } from '#ui/hooks/use-api';
import { useRequestOwner } from '#ui/hooks/request-owner';
import {
  type ApiRequest,
  asDaemonRequestError,
  invalidate,
  type ResourceMatch,
  useRequestFailureMessage,
} from '#ui/hooks/use-resource';
import type { Mutation, MutationOptions, MutationOutcome } from './types';

type Settled<R> = { result: R; error: null } | { result: undefined; error: DaemonRequestError };

/**
 * A daemon write as a page runs it: `busy` while it runs, then its `result` or a typed `error`
 * (with `message` worded for the page). `action` receives the input, the session request of
 * `boundary`, and an abort signal; it throws on failure (`sendJson` throws a
 * `DaemonRequestError`). A newer `run` or unmounting supersedes the one in flight, whose outcome
 * resolves `cancelled` and is not published. On success, every `invalidates` match refetches.
 */
export function useMutation<I, R>(
  action: (input: I, context: { api: ApiRequest; signal: AbortSignal }) => Promise<R>,
  options: MutationOptions<I, R> = {},
): Mutation<I, R> {
  const api = useApi(options.boundary ?? 'base');
  const describe = useRequestFailureMessage();
  const owner = useRequestOwner();
  const [busy, setBusy] = useState(false);
  const [settled, setSettled] = useState<Settled<R> | null>(null);
  const { invalidates } = options;

  const run = useCallback(
    async (input: I): Promise<MutationOutcome<R>> => {
      setBusy(true);
      setSettled(null);
      const outcome = await owner.run((signal) => action(input, { api, signal }));
      if (outcome.status === 'cancelled') return { status: 'cancelled' };
      setBusy(false);
      if (outcome.status === 'failed') {
        const error = asDaemonRequestError(outcome.error);
        setSettled({ result: undefined, error });
        return { status: 'failed', error };
      }
      setSettled({ result: outcome.value, error: null });
      const matches: ResourceMatch[] =
        typeof invalidates === 'function' ? invalidates(outcome.value, input) : (invalidates ?? []);
      for (const match of matches) invalidate(match);
      return { status: 'ok', result: outcome.value };
    },
    [action, api, owner, invalidates],
  );

  const reset = useCallback(() => {
    owner.cancel();
    setBusy(false);
    setSettled(null);
  }, [owner]);

  const error = settled?.error ?? null;
  return {
    run,
    reset,
    busy,
    ok: settled !== null && settled.error === null,
    result: settled?.result,
    error,
    message: error ? describe(error.daemon) : null,
  };
}
