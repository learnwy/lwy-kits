import {
  HOST_PROTOCOL,
  type Host,
  type HostCallResult,
  type HostChannel,
  type HostDownloadOutcome,
  type HostEvent,
  type HostMethod,
  type HostPresentation,
} from '#host/types';
import { type RequestMessage, isCallKey, isWire } from '#host/wire';

/** Default time a page waits for the host before a call fails. */
export const HOST_CALL_TIMEOUT_MS = 10_000;

/** The page side. Browser adapters inject a document-local call-key factory. */
export function createHostClient(
  channel: HostChannel,
  options: { timeoutMs?: number; callKey?: (id: number) => string } = {},
): Host & { close(): void } {
  const timeoutMs = options.timeoutMs ?? HOST_CALL_TIMEOUT_MS;
  let nextId = 1;
  let closed = false;
  const pending = new Map<
    number,
    {
      key?: string;
      settle(error?: Error, value?: unknown): void;
      cancel(error: Error): void;
    }
  >();
  const listeners = new Set<(event: HostEvent) => void>();
  const unsubscribe = channel.subscribe((message) => {
    if (closed || !isWire(message)) return;
    if (message.kind === 'reply') {
      const entry = pending.get(message.id);
      if (!entry || (message.callKey !== undefined && message.callKey !== entry.key)) return;
      entry.settle(
        message.ok ? undefined : new Error(message.error ?? 'host error'),
        message.result,
      );
    } else if (message.kind === 'event') {
      for (const listener of listeners) listener(message.event);
    }
  });
  function request(
    method: HostMethod,
    args: unknown[],
    signal?: AbortSignal | null,
  ): Promise<unknown> {
    if (signal?.aborted)
      return Promise.reject(new DOMException('The operation was aborted.', 'AbortError'));
    if (closed) return Promise.reject(new Error('host closed'));
    if (!Number.isSafeInteger(nextId))
      return Promise.reject(new Error('host request ids exhausted'));
    const id = nextId++;
    let key: string | undefined;
    try {
      if (method === 'call') key = options.callKey?.(id);
      if ((key !== undefined && !isCallKey(key)) || (signal && key === undefined))
        throw new Error('cancellable calls require a call identity');
    } catch {
      return Promise.reject(new Error('invalid host call identity'));
    }
    return new Promise((resolve, reject) => {
      const settle = (error?: Error, value?: unknown) => {
        if (!pending.delete(id)) return;
        clearTimeout(timer);
        signal?.removeEventListener('abort', aborted);
        if (error) reject(error);
        else resolve(value);
      };
      const cancel = (error: Error) => {
        settle(error);
        if (key !== undefined) {
          try {
            channel.send({ lwyHost: HOST_PROTOCOL, kind: 'cancel', id, callKey: key });
          } catch {
            /* The unavailable peer cannot retain local ownership. */
          }
        }
      };
      const aborted = () => cancel(new DOMException('The operation was aborted.', 'AbortError'));
      const timer = setTimeout(
        () => cancel(new Error(`host did not answer ${method} within ${timeoutMs}ms`)),
        timeoutMs,
      );
      pending.set(id, { key, settle, cancel });
      signal?.addEventListener('abort', aborted, { once: true });
      const message: RequestMessage = {
        lwyHost: HOST_PROTOCOL,
        kind: 'request',
        id,
        method,
        args,
        ...(key === undefined ? {} : { callKey: key }),
      };
      try {
        channel.send(message);
      } catch {
        settle(new Error('host channel unavailable'));
      }
    });
  }
  return {
    presentation: () => request('presentation', []) as Promise<HostPresentation>,
    call: (path, init = {}, control = {}) =>
      request('call', [path, init], control.signal) as Promise<HostCallResult>,
    store: {
      get: (key) => request('store.get', [key]),
      set: (key, value) => request('store.set', [key, value]) as Promise<void>,
      delete: (key) => request('store.delete', [key]) as Promise<void>,
    },
    notify: (title, body) => request('notify', [title, body]) as Promise<void>,
    open: (url) => request('open', [url]) as Promise<void>,
    clipboard: { write: (content) => request('clipboard.write', [content]) as Promise<void> },
    download: (name, content) =>
      request('download', [name, content]) as Promise<HostDownloadOutcome>,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    close() {
      if (closed) return;
      closed = true;
      unsubscribe();
      listeners.clear();
      for (const entry of pending.values()) entry.cancel(new Error('host closed'));
    },
  };
}
