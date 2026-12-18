import { type ConnectionStatus, statusOfResponse } from './connection-status';

/** Request options for `ApiSession.request` and `useApi`. */
export interface ApiOptions extends RequestInit {
  /**
   * When `true`, this request leaves the shared session's connection status unchanged (and
   * suppresses `useApi`'s `onConn` callback). Use for fire-and-forget telemetry, diagnostics,
   * or optional probes whose failure must not affect the shell's connection state.
   */
  ignoreConnectionStatus?: boolean;
}

/** The session's link and authentication health for its current token. */
export interface Connection {
  /** Whether the session is connected (`status === 'connected'`). */
  ok: boolean;
  /** Where the session stands; branch on this, and word it with `connectionStatusLabel`. */
  status: ConnectionStatus;
  /**
   * Raw, untranslated diagnostic text (`connecting…`, `invalid token`, `error 500`, ...).
   *
   * @deprecated This text is compatibility-only. Branch on `status` and call
   * `connectionStatusLabel(locale, status)` for localized wording. The field remains until every
   * app has switched.
   */
  msg: string;
}

export interface SessionState {
  token: string;
  connection: Connection;
}

const CONNECTING: Connection = { ok: false, status: 'connecting', msg: 'connecting…' };
const CONNECTED: Connection = { ok: true, status: 'connected', msg: 'connected' };
const INVALID_TOKEN: Connection = { ok: false, status: 'invalid-token', msg: 'invalid token' };
const OFFLINE: Connection = { ok: false, status: 'offline', msg: 'offline' };

export function isAbortError(error: unknown): boolean {
  return (
    typeof error === 'object' &&
    error !== null &&
    'name' in error &&
    (error as { name?: unknown }).name === 'AbortError'
  );
}

function answered(response: Response): Connection {
  const status = statusOfResponse(response.status, response.ok);
  if (status === 'connected') return CONNECTED;
  if (status === 'invalid-token') return INVALID_TOKEN;
  return { ok: false, status, msg: `error ${response.status}` };
}

/** Owns authentication changes and request status; browser storage and fetch are injected. */
export class ApiSession {
  private state: SessionState;
  private readonly listeners = new Set<() => void>();
  private readonly persist: (token: string) => void;
  private readonly send: typeof fetch;

  constructor(token: string, persist: (token: string) => void, send: typeof fetch) {
    this.persist = persist;
    this.send = send;
    this.state = { token, connection: CONNECTING };
  }

  snapshot = () => this.state;
  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  setToken(token: string) {
    if (token === this.state.token) return;
    this.persist(token);
    this.publish({ token, connection: CONNECTING });
  }

  async request(boundary: string, path: string, options: ApiOptions = {}): Promise<Response> {
    const token = this.state.token;
    const { ignoreConnectionStatus, ...requestInit } = options;
    const hash = path.indexOf('#');
    const resource = hash < 0 ? path : path.slice(0, hash);
    const fragment = hash < 0 ? '' : path.slice(hash);
    const query = resource.indexOf('?');
    const params = new URLSearchParams(query < 0 ? '' : resource.slice(query + 1));
    const url =
      boundary && boundary !== 'base' && !params.has('boundary')
        ? `${resource}${query < 0 ? '?' : '&'}boundary=${encodeURIComponent(boundary)}${fragment}`
        : path;
    const headers = new Headers(requestInit.headers);
    if (!headers.has('Authorization')) headers.set('Authorization', `Bearer ${token}`);
    if (requestInit.body && !headers.has('Content-Type'))
      headers.set('Content-Type', 'application/json');
    try {
      const response = await this.send(url, { ...requestInit, headers });
      if (!ignoreConnectionStatus && token === this.state.token && !requestInit.signal?.aborted) {
        this.publish({ token, connection: answered(response) });
      }
      return response;
    } catch (error) {
      if (
        !ignoreConnectionStatus &&
        token === this.state.token &&
        !requestInit.signal?.aborted &&
        !isAbortError(error)
      ) {
        this.publish({ token, connection: OFFLINE });
      }
      throw error;
    }
  }

  private publish(state: SessionState) {
    if (
      state.token === this.state.token &&
      state.connection.ok === this.state.connection.ok &&
      state.connection.status === this.state.connection.status &&
      state.connection.msg === this.state.connection.msg
    ) {
      return;
    }
    this.state = state;
    for (const listener of this.listeners) listener();
  }
}
