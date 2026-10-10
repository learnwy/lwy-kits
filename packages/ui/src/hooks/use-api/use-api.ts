import { useCallback, useSyncExternalStore } from 'react';
import { ApiSession } from './session';

export type ApiOptions = RequestInit;
export type ConnCallback = (ok: boolean, msg: string) => void;
const TOKEN_KEY = 'lwy-token';
let session: ApiSession | undefined;

function browserSession(): ApiSession {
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
          const { ok, msg } = owner.snapshot().connection;
          onConn?.(ok, msg);
        }
      }
    },
    [boundary, token, onConn],
  );
}
