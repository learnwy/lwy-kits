/** The protocol identifier every wire message carries. */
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

/**
 * A duplex message channel: `send` posts one message to the peer, `subscribe` registers a
 * listener for messages from the peer and returns an unsubscribe. The browser adapters wrap
 * `postMessage` and filter by source and origin before calling the listener.
 */
export interface HostChannel {
  send(message: unknown): void;
  subscribe(listener: (message: unknown) => void): () => void;
}
