import type {
  HostCallInit,
  HostCallResult,
  HostContent,
  HostDownloadOutcome,
  HostEvent,
  HostPresentation,
} from './host-wire.generated';
import { hostMethodValues } from './host-wire.generated';

// The wire data types are generated from the Rust contract (`lwy-wire`); this module keeps
// their established public names and adds the behaviour interfaces written by hand.
export {
  HOST_PROTOCOL,
  type HostCallInit,
  type HostCallResult,
  type HostContent,
  type HostDownloadOutcome,
  type HostEvent,
  type HostMethod,
  type HostMode,
  type HostPresentation,
} from './host-wire.generated';

/** The closed set of request methods on the wire, in contract order. */
export const HOST_METHODS = hostMethodValues;

/**
 * The most bytes a host accepts in one {@link HostContent} (16 MiB, decoded); the Rust
 * contract's `HOST_CONTENT_MAX_BYTES`.
 */
export const HOST_CONTENT_MAX_BYTES = 16 * 1024 * 1024;

export {
  createHostCallOwner,
  type HostCallOwner,
  type HostCallGeneration,
  type HostCallLease,
} from './call-owner';

/** Local call controls; never serialized into HostCallInit. */
export interface HostCallOptions {
  signal?: AbortSignal | null;
}
/** The host's execution owner supplies this context, never the page. */
export interface HostCallContext {
  signal: AbortSignal;
}

/** What an extension page can do through its host. */
export interface Host {
  presentation(): Promise<HostPresentation>;
  call(path: string, init?: HostCallInit, options?: HostCallOptions): Promise<HostCallResult>;
  store: {
    get(key: string): Promise<unknown>;
    set(key: string, value: unknown): Promise<void>;
    delete(key: string): Promise<void>;
  };
  notify(title: string, body?: string): Promise<void>;
  open(url: string): Promise<void>;
  clipboard: {
    /** Put text (`text`) or bytes (`base64`) of one media type on the system clipboard. */
    write(content: HostContent): Promise<void>;
  };
  /** Offer content as a file named `name`; resolves with what the person chose. */
  download(name: string, content: HostContent): Promise<HostDownloadOutcome>;
  subscribe(listener: (event: HostEvent) => void): () => void;
}

/** What a shell implements to host a page. Every method may reject; the page sees the message. */
export interface HostHandlers {
  presentation(): HostPresentation;
  call(path: string, init: HostCallInit, context?: HostCallContext): Promise<HostCallResult>;
  storeGet(key: string): Promise<unknown>;
  storeSet(key: string, value: unknown): Promise<void>;
  storeDelete(key: string): Promise<void>;
  notify(title: string, body?: string): Promise<void>;
  open(url: string): Promise<void>;
  /** Receives content the server has checked with {@link checkHostContent}. */
  clipboardWrite(content: HostContent): Promise<void>;
  /** Receives a checked name ({@link checkDownloadName}) and checked content. */
  download(name: string, content: HostContent): Promise<HostDownloadOutcome>;
}

/**
 * A duplex message channel: `send` posts one message to the peer, `subscribe` registers a
 * listener for messages from the peer and returns an unsubscribe. The browser adapters wrap
 * `postMessage` and filter by source and origin before calling the listener.
 */
export interface HostChannel {
  send(message: unknown): void;
  subscribe(listener: (message: unknown) => void): () => void;
}
