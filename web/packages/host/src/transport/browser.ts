import { hexFromBytes } from '@learnwy/presentation';
import { createHostClient } from './client';
import { createHostServer } from './server';
import { isCallId, isCallKey, isWire } from '#host/wire';
import {
  createHostCallOwner,
  type HostCallOwner,
  type Host,
  type HostEvent,
  type HostHandlers,
} from '#host/types';

/** The WebKit message handler name a native shell installs, and the DOM event it replies on. */
export const WEBKIT_HANDLER = 'lwyHost';
export const WEBKIT_EVENT = 'lwy-host-message';

interface WebKitBridge {
  webkit?: { messageHandlers?: Record<string, { postMessage(message: unknown): void }> };
}

/**
 * The origin of a document framed sandboxed without `allow-same-origin`, as `MessageEvent.origin`
 * reports it. The web app frames every extension page this way, so the page cannot read the
 * web app's storage or call the daemon with the web app's token.
 */
export const OPAQUE_ORIGIN = 'null';

/** Whether this document runs inside a frame (its parent is another window). */
export function isFramed(): boolean {
  if (typeof window === 'undefined') return false;
  try {
    const parent = window.parent;
    return parent != null && parent !== window;
  } catch {
    return true;
  }
}

/**
 * Browser adapter for the page: the host is `window.parent`. Requests are posted to it with
 * target origin `'*'`, because a sandboxed page has an opaque origin and cannot name the
 * web app's; a request carries no secret (the host attaches the scoped token). Only messages
 * whose source is that parent window are accepted. Throws when the page is not embedded, so a
 * standalone open fails loudly instead of waiting on a host that is not there.
 */
export function connectHost(options: { timeoutMs?: number } = {}): Host & { close(): void } {
  if (typeof window === 'undefined') throw new Error('not embedded in an lwy host');
  // A native shell (a WebKit web view) comes first: it installs a message handler and delivers
  // replies as DOM events on this window.
  let documentKey: string | undefined;
  const clientOptions = {
    ...options,
    callKey: (id: number) => {
      if (documentKey === undefined) {
        // 128 CSPRNG bits; getRandomValues also works on established insecure HTTP origins.
        const bytes = new Uint8Array(16);
        globalThis.crypto.getRandomValues(bytes);
        documentKey = hexFromBytes(bytes);
      }
      return `${documentKey}:${id}`;
    },
  };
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
      clientOptions,
    );
  }
  if (!isFramed()) throw new Error('not embedded in an lwy host');
  const parent = window.parent;
  return createHostClient(
    {
      send: (message) => parent.postMessage(message, '*'),
      subscribe(listener) {
        const handler = (event: MessageEvent) => {
          if (event.source !== parent) return;
          listener(event.data);
        };
        window.addEventListener('message', handler);
        return () => window.removeEventListener('message', handler);
      },
    },
    clientOptions,
  );
}

let documentHost: (Host & { close(): void }) | null | undefined;

/**
 * This document's one host client, or `undefined` when the page has no host (a top-level
 * window without a native bridge). Every caller in a document shares the client, so two
 * clients never number requests on the same channel and resolve each other's replies.
 */
export function pageHost(): Host | undefined {
  if (documentHost === undefined) {
    try {
      documentHost = connectHost();
    } catch {
      documentHost = null;
    }
  }
  return documentHost ?? undefined;
}

/** Whether this document runs in a native shell's web view (a WebKit message handler). */
export function hasNativeHost(): boolean {
  return (
    typeof window !== 'undefined' &&
    Boolean((window as unknown as WebKitBridge).webkit?.messageHandlers?.[WEBKIT_HANDLER])
  );
}

/**
 * What hosts `win`: a native shell's web view (`native`, its WebKit message handler comes
 * first, as in {@link connectHost}), a parent window (`framed`, the web app's extension frame),
 * or nothing (`none`, a top-level window opened on its own). The page's entry decides from this
 * whether it has a daemon to ask, for example
 * `standalone = location.protocol === 'file:' && hostPresence(window) === 'none'`.
 */
export function hostPresence(win: Window): 'native' | 'framed' | 'none' {
  if ((win as unknown as WebKitBridge).webkit?.messageHandlers?.[WEBKIT_HANDLER]) return 'native';
  try {
    return win.parent != null && win.parent !== win ? 'framed' : 'none';
  } catch {
    // A cross-origin parent that refuses even the comparison is still a parent.
    return 'framed';
  }
}

/**
 * Browser adapter for the shell: serve one iframe. Only messages whose source is that frame's
 * window and whose origin is `origin` are answered, and replies go to that window alone. For a
 * sandboxed frame pass {@link OPAQUE_ORIGIN}: an opaque origin cannot be named as a target, so
 * replies are posted to the frame's window with target `'*'`.
 */
export function serveHostInIframe(
  iframe: HTMLIFrameElement,
  handlers: HostHandlers,
  origin: string,
  owner?: HostCallOwner,
): { emit(event: HostEvent): void; close(): void } {
  const target = origin === OPAQUE_ORIGIN ? '*' : origin;
  const owned = owner ?? createHostCallOwner();
  let receive: ((message: unknown) => void) | undefined;
  const bind = () =>
    createHostServer(
      {
        send: (message) => iframe.contentWindow?.postMessage(message, target),
        subscribe(listener) {
          receive = listener;
          return () => {
            if (receive === listener) receive = undefined;
          };
        },
      },
      handlers,
      owned,
    );
  let server = bind();
  let documentKey: string | undefined;
  let changedBeforeLoad = false;
  let firstLoad = true;
  const retire = () => {
    server.close();
    server = bind();
  };
  const message = (event: MessageEvent) => {
    if (!iframe.contentWindow || event.source !== iframe.contentWindow || event.origin !== origin)
      return;
    const value: unknown = event.data;
    if (
      isWire(value) &&
      value.kind === 'request' &&
      value.method === 'call' &&
      isCallId(value.id) &&
      isCallKey(value.callKey)
    ) {
      // connectHost keys are <document nonce>:<id>. Other low-level keys keep legacy load handling.
      const suffix = `:${value.id}`;
      const nonce = value.callKey.endsWith(suffix) ? value.callKey.slice(0, -suffix.length) : '';
      if (nonce && nonce !== documentKey) {
        retire();
        documentKey = nonce;
        changedBeforeLoad = true;
      }
    }
    receive?.(value);
  };
  const loaded = () => {
    // A new document can post before its load event: those calls already belong to its nonce.
    if (changedBeforeLoad) {
      changedBeforeLoad = false;
      firstLoad = false;
      return;
    }
    if (firstLoad) {
      firstLoad = false;
      return;
    }
    retire();
    documentKey = undefined;
  };
  window.addEventListener('message', message);
  iframe.addEventListener('load', loaded);
  return {
    emit: (event) => server.emit(event),
    close() {
      window.removeEventListener('message', message);
      iframe.removeEventListener('load', loaded);
      server.close();
      if (!owner) owned.close();
    },
  };
}
