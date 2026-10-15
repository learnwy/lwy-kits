import { useCallback, useSyncExternalStore } from 'react';
import { WEBKIT_HANDLER, connectHost } from '@lwy/host';
import type { ConnectionStatus } from './connection-status';
import { ApiSession } from './session';

export type ApiOptions = RequestInit;
export type ConnCallback = (ok: boolean, msg: string, status: ConnectionStatus) => void;
const TOKEN_KEY = 'lwy-token';
/** The placeholder token of a session whose host attaches the real one. */
export const HOST_TOKEN = 'host';
let session: ApiSession | undefined;

/**
 * Under a native host (an lwy app's web view) the page holds no token: every request goes to
 * the host, which attaches a token scoped to this extension. Returns `undefined` elsewhere.
 */
function hostedSession(): ApiSession | undefined {
  const bridge = (window as unknown as { webkit?: { messageHandlers?: Record<string, unknown> } })
    .webkit?.messageHandlers?.[WEBKIT_HANDLER];
  if (!bridge) return undefined;
  const host = connectHost();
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
      token = window.localStorage.getItem(TOKEN_KEY) || '';
    } catch {
      /* storage blocked */
    }
    session = new ApiSession(
      token,
      (value) => {
        try {
          window.localStorage.setItem(TOKEN_KEY, value);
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
