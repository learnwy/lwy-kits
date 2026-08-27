// useApi — bearer-authed fetch bound to a boundary. Ports the old ctx.api():
//  - Authorization: Bearer <token from localStorage 'lwy-token'>
//  - auto-appends ?boundary=<b> for non-base boundaries (unless already present)
//  - reports connection state via onConn(ok, msg)
import { useCallback } from 'react';

export interface ApiOptions extends RequestInit {}
export type ConnCallback = (ok: boolean, msg: string) => void;

const TOKEN_KEY = 'lwy-token';

export function getToken(): string {
  try { return window.localStorage.getItem(TOKEN_KEY) || ''; } catch { return ''; }
}
export function setToken(t: string): void {
  try { window.localStorage.setItem(TOKEN_KEY, t); } catch { /* blocked */ }
}

export function useApi(boundary: string = 'base', onConn?: ConnCallback) {
  return useCallback(
    async (path: string, opts: ApiOptions = {}): Promise<Response> => {
      let url = path;
      if (boundary && boundary !== 'base' && !/[?&]boundary=/.test(url)) {
        url += (url.includes('?') ? '&' : '?') + 'boundary=' + encodeURIComponent(boundary);
      }
      const headers: Record<string, string> = {
        Authorization: 'Bearer ' + getToken(),
        ...((opts.headers as Record<string, string>) || {}),
      };
      if (opts.body && !headers['Content-Type']) headers['Content-Type'] = 'application/json';
      try {
        const res = await fetch(url, { ...opts, headers });
        onConn?.(res.ok, res.status === 401 ? 'invalid token' : res.ok ? 'connected' : 'error ' + res.status);
        return res;
      } catch (e) {
        onConn?.(false, 'offline');
        throw e;
      }
    },
    [boundary, onConn],
  );
}
