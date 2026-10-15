import {
  HOST_PROTOCOL,
  type Host,
  type HostCallResult,
  type HostChannel,
  type HostDownloadOutcome,
  type HostEvent,
  type HostMethod,
  type HostPresentation,
} from './types';
import { type RequestMessage, isWire } from './wire';

/** Default time a page waits for the host before a call fails. */
export const HOST_CALL_TIMEOUT_MS = 10_000;

/** The page side: a {@link Host} over a channel. */
export function createHostClient(
  channel: HostChannel,
  options: { timeoutMs?: number } = {},
): Host & { close(): void } {
  const timeoutMs = options.timeoutMs ?? HOST_CALL_TIMEOUT_MS;
  let nextId = 1;
  const pending = new Map<
    number,
    { resolve: (value: unknown) => void; reject: (error: Error) => void; timer: unknown }
  >();
  const listeners = new Set<(event: HostEvent) => void>();
  const unsubscribe = channel.subscribe((message) => {
    if (!isWire(message)) return;
    if (message.kind === 'reply') {
      const entry = pending.get(message.id);
      if (!entry) return;
      pending.delete(message.id);
      clearTimeout(entry.timer as ReturnType<typeof setTimeout>);
      if (message.ok) entry.resolve(message.result);
      else entry.reject(new Error(message.error ?? 'host error'));
    } else if (message.kind === 'event') {
      for (const listener of listeners) listener(message.event);
    }
  });
  function request(method: HostMethod, args: unknown[]): Promise<unknown> {
    const id = nextId++;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        pending.delete(id);
        reject(new Error(`host did not answer ${method} within ${timeoutMs}ms`));
      }, timeoutMs);
      pending.set(id, { resolve, reject, timer });
      const message: RequestMessage = { lwyHost: HOST_PROTOCOL, kind: 'request', id, method, args };
      channel.send(message);
    });
  }
  return {
    presentation: () => request('presentation', []) as Promise<HostPresentation>,
    call: (path, init = {}) => request('call', [path, init]) as Promise<HostCallResult>,
    store: {
      get: (key) => request('store.get', [key]),
      set: (key, value) => request('store.set', [key, value]) as Promise<void>,
      delete: (key) => request('store.delete', [key]) as Promise<void>,
    },
    notify: (title, body) => request('notify', [title, body]) as Promise<void>,
    open: (url) => request('open', [url]) as Promise<void>,
    clipboard: {
      write: (content) => request('clipboard.write', [content]) as Promise<void>,
    },
    download: (name, content) =>
      request('download', [name, content]) as Promise<HostDownloadOutcome>,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    close() {
      unsubscribe();
      for (const [id, entry] of pending) {
        clearTimeout(entry.timer as ReturnType<typeof setTimeout>);
        entry.reject(new Error('host closed'));
        pending.delete(id);
      }
    },
  };
}
