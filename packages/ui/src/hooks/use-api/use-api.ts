import { useCallback, useSyncExternalStore } from 'react';
import { hasNativeHost, pageHost } from '@lwy/host';
import type { ConnectionStatus } from './connection-status';
import { browserStorage, kitStorageKeys } from '../use-local-storage';
import { ApiSession } from './session';

export type ApiOptions = RequestInit;
export type ConnCallback = (ok: boolean, msg: string, status: ConnectionStatus) => void;
const TOKEN_KEY = kitStorageKeys.token;
/** The placeholder token of a session whose host attaches the real one. */
export const HOST_TOKEN = 'host';
let session: ApiSession | undefined;
let preferHost = false;

/**
 * Opts this document into the host's session wherever it has one: a native shell, or the
 * console's extension frame (a same-origin iframe whose parent serves `lwy.host.v1`). Every
 * request then goes through `host.call`, which attaches the extension's scoped token, so the
 * page never reads the console's own token from the storage the frame shares with it. A static
 * extension page calls this once at its entry, before anything renders or requests; a document
 * without a host (opened on its own) keeps the browser session.
 */
export function preferHostSession(): void {
  preferHost = true;
}

/**
 * Under a native host (an lwy app's web view), or any host after `preferHostSession`, the page
 * holds no token: every request goes to the host, which attaches a token scoped to this
 * extension. Returns `undefined` elsewhere.
 */
function hostedSession(): ApiSession | undefined {
  if (!hasNativeHost() && !preferHost) return undefined;
  const host = pageHost();
  if (!host) return undefined;
  const send: typeof fetch = async (input, init = {}) => {
    const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
    const headers: Record<string, string> = {};
    new Headers(init.headers).forEach((value, key) => {
      if (key.toLowerCase() !== 'authorization') headers[key] = value;
    });
    const result = await host.call(url, {
      method: init.method ?? 'GET',
      headers,
      body: typeof init.body === 'string' ? init.body : undefined,
    });
    return new Response(result.body, { status: result.status, headers: result.headers });
  };
  return new ApiSession(HOST_TOKEN, () => {}, send);
}

function browserSession(): ApiSession {
  if (!session) session = hostedSession();
  if (!session) {
    let token = '';
    try {
      token = browserStorage()?.getItem(TOKEN_KEY) || '';
    } catch {
      /* storage blocked */
    }
    session = new ApiSession(
      token,
      (value) => {
        try {
          browserStorage()?.setItem(TOKEN_KEY, value);
        } catch {
          /* storage blocked */
        }
      },
      (...args) => fetch(...args),
    );
    // One listener for this document's session; other tabs and proxied iframes share the token.
    window.addEventListener('storage', (event) => {
      if (event.key === TOKEN_KEY || event.key === null) session?.setToken(event.newValue || '');
    });
  }
  return session;
}

export function getToken(): string {
  return browserSession().snapshot().token;
}
export function setToken(token: string): void {
  browserSession().setToken(token);
}

export function useApiSession() {
  const owner = browserSession();
  return useSyncExternalStore(owner.subscribe, owner.snapshot);
}

export function useApi(boundary = 'base', onConn?: ConnCallback) {
  const { token } = useApiSession();
  return useCallback(
    async (path: string, options: ApiOptions = {}) => {
      const owner = browserSession();
      try {
        return await owner.request(boundary, path, options);
      } finally {
        if (!options.signal?.aborted) {
          const { ok, msg, status } = owner.snapshot().connection;
          onConn?.(ok, msg, status);
        }
      }
    },
    [boundary, token, onConn],
  );
}
