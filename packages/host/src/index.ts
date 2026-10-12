/**
 * The lwy host API, version 1 (arch/21). An extension page talks to "the host" — the console
 * shell around its iframe today, a native web view tomorrow — through one small, versioned
 * surface, and never holds a daemon token: every daemon call is made by the host with a token
 * scoped to that one extension.
 *
 * Two halves share one wire protocol over `postMessage`-shaped channels:
 * - `createHostClient` / `connectHost` run inside the page and expose a {@link Host}.
 * - `createHostServer` / `serveHostInIframe` run in the shell and answer with {@link HostHandlers}.
 *
 * The channel abstraction ({@link HostChannel}) is deliberately tiny so both halves are testable
 * without a browser and a different transport (a WebKit message handler) is one more adapter.
 */

export const HOST_PROTOCOL = 'lwy.host.v1' as const;

/** Presentation the host asks the page to follow; same vocabulary as `@lwy/presentation`. */
export interface HostPresentation {
  mode?: 'system' | 'light' | 'dark';
  palette?: string;
  language?: string;
}

/** A daemon call from a page: the host attaches the extension's scoped token. */
export interface HostCallInit {
  method?: string;
  headers?: Record<string, string>;
  body?: string;
}

/** The daemon's answer, flattened so it crosses any message channel. */
export interface HostCallResult {
  status: number;
  headers: Record<string, string>;
  body: string;
}

/** An event pushed by the host, e.g. `{ type: 'store.changed', data: { key } }`. */
export interface HostEvent {
  type: string;
  data?: unknown;
}

/** What an extension page can do through its host. */
export interface Host {
  presentation(): Promise<HostPresentation>;
  call(path: string, init?: HostCallInit): Promise<HostCallResult>;
  store: {
    get(key: string): Promise<unknown>;
    set(key: string, value: unknown): Promise<void>;
    delete(key: string): Promise<void>;
  };
  notify(title: string, body?: string): Promise<void>;
  open(url: string): Promise<void>;
  subscribe(listener: (event: HostEvent) => void): () => void;
}

/** What a shell implements to host a page. Every method may reject; the page sees the message. */
export interface HostHandlers {
  presentation(): HostPresentation;
  call(path: string, init: HostCallInit): Promise<HostCallResult>;
  storeGet(key: string): Promise<unknown>;
  storeSet(key: string, value: unknown): Promise<void>;
  storeDelete(key: string): Promise<void>;
  notify(title: string, body?: string): Promise<void>;
  open(url: string): Promise<void>;
}

/** The closed set of request methods on the wire. */
export const HOST_METHODS = [
  'presentation',
  'call',
  'store.get',
  'store.set',
  'store.delete',
  'notify',
  'open',
] as const;
export type HostMethod = (typeof HOST_METHODS)[number];

interface RequestMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'request';
  id: number;
  method: HostMethod;
  args: unknown[];
}
interface ReplyMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'reply';
  id: number;
  ok: boolean;
  result?: unknown;
  error?: string;
}
interface EventMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'event';
  event: HostEvent;
}
type WireMessage = RequestMessage | ReplyMessage | EventMessage;

/**
 * A duplex message channel: `send` posts one message to the peer, `subscribe` registers a
 * listener for messages from the peer and returns an unsubscribe. The browser adapters wrap
 * `postMessage` and filter by source and origin before calling the listener.
 */
export interface HostChannel {
  send(message: unknown): void;
  subscribe(listener: (message: unknown) => void): () => void;
}

function isWire(value: unknown): value is WireMessage {
  return (
    typeof value === 'object' &&
    value !== null &&
    (value as { lwyHost?: unknown }).lwyHost === HOST_PROTOCOL &&
    typeof (value as { kind?: unknown }).kind === 'string'
  );
}

function isMethod(value: unknown): value is HostMethod {
  return typeof value === 'string' && (HOST_METHODS as readonly string[]).includes(value);
}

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

/** The shell side: answer requests over a channel and push events. */
export function createHostServer(
  channel: HostChannel,
  handlers: HostHandlers,
): { emit(event: HostEvent): void; close(): void } {
  const unsubscribe = channel.subscribe((message) => {
    if (!isWire(message) || message.kind !== 'request') return;
    const { id } = message;
    const reply = (ok: boolean, result?: unknown, error?: string) => {
      const out: ReplyMessage = { lwyHost: HOST_PROTOCOL, kind: 'reply', id, ok, result, error };
      channel.send(out);
    };
    if (typeof id !== 'number' || !isMethod(message.method) || !Array.isArray(message.args)) {
      if (typeof id === 'number') reply(false, undefined, 'unknown host method');
      return;
    }
    dispatch(handlers, message.method, message.args).then(
      (result) => reply(true, result),
      (error: unknown) =>
        reply(false, undefined, error instanceof Error ? error.message : String(error)),
    );
  });
  return {
    emit(event) {
      const out: EventMessage = { lwyHost: HOST_PROTOCOL, kind: 'event', event };
      channel.send(out);
    },
    close: unsubscribe,
  };
}

function str(value: unknown, what: string): string {
  if (typeof value !== 'string') throw new Error(`${what} must be a string`);
  return value;
}

async function dispatch(
  handlers: HostHandlers,
  method: HostMethod,
  args: unknown[],
): Promise<unknown> {
  switch (method) {
    case 'presentation':
      return handlers.presentation();
    case 'call': {
      const init = (args[1] ?? {}) as HostCallInit;
      if (typeof init !== 'object' || init === null) throw new Error('call init must be an object');
      return handlers.call(str(args[0], 'path'), init);
    }
    case 'store.get':
      return handlers.storeGet(str(args[0], 'key'));
    case 'store.set':
      return handlers.storeSet(str(args[0], 'key'), args[1]);
    case 'store.delete':
      return handlers.storeDelete(str(args[0], 'key'));
    case 'notify':
      return handlers.notify(
        str(args[0], 'title'),
        args[1] === undefined ? undefined : str(args[1], 'body'),
      );
    case 'open':
      return handlers.open(str(args[0], 'url'));
  }
}

/**
 * Browser adapter for the page: the host is `window.parent`, and only messages from that
 * window on the page's own origin are accepted. Throws when the page is not embedded, so a
 * standalone open fails loudly instead of waiting on a host that is not there.
 */
/** The WebKit message handler name a native shell installs, and the DOM event it replies on. */
export const WEBKIT_HANDLER = 'lwyHost';
export const WEBKIT_EVENT = 'lwy-host-message';

interface WebKitBridge {
  webkit?: { messageHandlers?: Record<string, { postMessage(message: unknown): void }> };
}

export function connectHost(options: { timeoutMs?: number } = {}): Host & { close(): void } {
  if (typeof window === 'undefined') throw new Error('not embedded in an lwy host');
  // A native shell (a WebKit web view) comes first: it installs a message handler and delivers
  // replies as DOM events on this window.
  const native = (window as unknown as WebKitBridge).webkit?.messageHandlers?.[WEBKIT_HANDLER];
  if (native) {
    return createHostClient(
      {
        send: (message) => native.postMessage(message),
        subscribe(listener) {
          const handler = (event: Event) => listener((event as CustomEvent).detail);
          window.addEventListener(WEBKIT_EVENT, handler);
          return () => window.removeEventListener(WEBKIT_EVENT, handler);
        },
      },
      options,
    );
  }
  if (window.parent === window) throw new Error('not embedded in an lwy host');
  const parent = window.parent;
  const origin = window.location.origin;
  return createHostClient(
    {
      send: (message) => parent.postMessage(message, origin),
      subscribe(listener) {
        const handler = (event: MessageEvent) => {
          if (event.source !== parent || event.origin !== origin) return;
          listener(event.data);
        };
        window.addEventListener('message', handler);
        return () => window.removeEventListener('message', handler);
      },
    },
    options,
  );
}

/**
 * Browser adapter for the shell: serve one iframe. Only messages whose source is that frame's
 * window and whose origin is `origin` are answered, and replies go to that window alone.
 */
export function serveHostInIframe(
  iframe: HTMLIFrameElement,
  handlers: HostHandlers,
  origin: string,
): { emit(event: HostEvent): void; close(): void } {
  return createHostServer(
    {
      send: (message) => iframe.contentWindow?.postMessage(message, origin),
      subscribe(listener) {
        const handler = (event: MessageEvent) => {
          if (!iframe.contentWindow || event.source !== iframe.contentWindow) return;
          if (event.origin !== origin) return;
          listener(event.data);
        };
        window.addEventListener('message', handler);
        return () => window.removeEventListener('message', handler);
      },
    },
    handlers,
  );
}
