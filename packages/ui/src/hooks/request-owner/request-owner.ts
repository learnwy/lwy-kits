import { useEffect, useState } from 'react';
import type { OwnedResult, RequestOwner } from './types';

/**
 * A request owner: each `run` aborts the one before it, and only the latest may publish, even
 * when the transport ignores the abort. `cancel` aborts the current one.
 */
export function createRequestOwner(): RequestOwner {
  let current: AbortController | undefined;
  return {
    async run<T>(request: (signal: AbortSignal) => Promise<T>): Promise<OwnedResult<T>> {
      current?.abort();
      const controller = new AbortController();
      current = controller;
      try {
        const value = await request(controller.signal);
        return controller.signal.aborted ? { status: 'cancelled' } : { status: 'loaded', value };
      } catch (error) {
        if (controller.signal.aborted) return { status: 'cancelled' };
        return { status: 'failed', error };
      } finally {
        if (current === controller) current = undefined;
      }
    },
    cancel() {
      current?.abort();
      current = undefined;
    },
  };
}

/** A request owner for a component; its request in flight is cancelled on unmount. */
export function useRequestOwner(): RequestOwner {
  const [owner] = useState(createRequestOwner);
  useEffect(() => () => owner.cancel(), [owner]);
  return owner;
}
