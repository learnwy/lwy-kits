import type {
  HostCallInit,
  HostCallResult,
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
  type HostEvent,
  type HostMethod,
  type HostMode,
  type HostPresentation,
} from './host-wire.generated';

/** The closed set of request methods on the wire, in contract order. */
export const HOST_METHODS = hostMethodValues;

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

/**
 * A duplex message channel: `send` posts one message to the peer, `subscribe` registers a
 * listener for messages from the peer and returns an unsubscribe. The browser adapters wrap
 * `postMessage` and filter by source and origin before calling the listener.
 */
export interface HostChannel {
  send(message: unknown): void;
  subscribe(listener: (message: unknown) => void): () => void;
}
