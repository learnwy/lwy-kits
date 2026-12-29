import {
  createContext,
  createElement,
  type ReactNode,
  useCallback,
  useContext,
  useSyncExternalStore,
} from 'react';
import { hasNativeHost, isFramed, pageHost } from '@learnwy/host';
import type { ConnectionStatus } from './connection-status';
import { browserStorage, kitStorageKeys } from '#ui/hooks/use-local-storage';
import { type ApiOptions, ApiSession, isAbortError } from './session';

export type { ApiOptions };
export type ConnCallback = (ok: boolean, msg: string, status: ConnectionStatus) => void;
const TOKEN_KEY = kitStorageKeys.token;
/** The placeholder token of a session whose host attaches the real one. */
export const HOST_TOKEN = 'host';
/** Statuses the Fetch standard gives no body: a `Response` built with one throws. */
const NULL_BODY_STATUSES = new Set([101, 103, 204, 205, 304]);
let session: ApiSession | undefined;
let preferHost = false;

const ApiSessionContext = createContext<ApiSession | null>(null);

/** Props for {@link ApiSessionProvider}. */
export interface ApiSessionProviderProps {
  /** Scoped session used by every `useApi` / `useResource` / `useMutation` call in this subtree. */
  session: ApiSession;
  children: ReactNode;
}

/**
 * Scopes `useApi` and `useApiSession` within a subtree (for example a same-tree Boundary plugin
 * mounted by `@learnwy/plugin-sdk`) to an isolated {@link ApiSession} without exposing or mutating
 * the host shell's primary session.
 */
export function ApiSessionProvider({ session: scoped, children }: ApiSessionProviderProps) {
  return createElement(ApiSessionContext.Provider, { value: scoped }, children);
}

/**
 * @deprecated New code should remove this call because native, framed, and host sessions are
 * selected automatically. The opt-in switch remains only for pages written before that default;
 * it changes nothing for a framed page or a native shell. A top-level document that calls it still
 * keeps the browser session, because it has no host.
 */
export function preferHostSession(): void {
  preferHost = true;
}

/**
 * Under a native host (an lwy app's web view) or inside a frame (the web app's sandboxed
 * extension frame, whose parent serves `lwy.host.v1`), the page holds no token and never reads
 * the token key: every request goes to the host, which attaches a token scoped to this
 * extension. Returns `undefined` for a top-level document, which keeps the browser session.
 */
function hostedSession(): ApiSession | undefined {
  if (!hasNativeHost() && !isFramed() && !preferHost) return undefined;
  const host = pageHost();
  if (!host) return undefined;
  const send: typeof fetch = async (input, init = {}) => {
    const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
    const headers: Record<string, string> = {};
    new Headers(init.headers).forEach((value, key) => {
      if (key.toLowerCase() !== 'authorization') headers[key] = value;
    });
    const result = await host.call(
      url,
      {
        method: init.method ?? 'GET',
        headers,
        body: typeof init.body === 'string' ? init.body : undefined,
      },
      {
        signal: init.signal === undefined && input instanceof Request ? input.signal : init.signal,
      },
    );
    // Both hosts send `''` for an empty answer (the wire's `body` is a required string), and
    // `Response` refuses any body, even an empty one, for a null-body status.
    const body = NULL_BODY_STATUSES.has(result.status) ? null : result.body;
    return new Response(body, { status: result.status, headers: result.headers });
  };
  return new ApiSession(
    HOST_TOKEN,
    () => {
      /* native host owns the token; page never persists one */
    },
    send,
  );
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
      // biome-ignore lint/plugin: browserSession is @learnwy/ui's default browser fetch transport owner
      (...args) => fetch(...args),
    );
    // One listener for this document's session; the web app's other tabs share the token.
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
  const injected = useContext(ApiSessionContext);
  const owner = injected ?? browserSession();
  return useSyncExternalStore(owner.subscribe, owner.snapshot);
}

export function useApi(boundary = 'base', onConn?: ConnCallback) {
  const injected = useContext(ApiSessionContext);
  const owner = injected ?? browserSession();
  const { token } = useSyncExternalStore(owner.subscribe, owner.snapshot);
  return useCallback(
    async (path: string, options: ApiOptions = {}) => {
      let aborted = false;
      try {
        return await owner.request(boundary, path, options);
      } catch (error) {
        aborted = isAbortError(error);
        throw error;
      } finally {
        if (!aborted && !options.signal?.aborted && !options.ignoreConnectionStatus) {
          const { ok, msg, status } = owner.snapshot().connection;
          onConn?.(ok, msg, status);
        }
      }
    },
    [owner, boundary, token, onConn],
  );
}
