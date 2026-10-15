import { type ConnectionStatus, statusOfResponse } from './connection-status';

/** The outcome of the session's last request for its current token. */
export interface Connection {
  ok: boolean;
  /** Where the session stands; branch on this, and word it with `connectionStatusLabel`. */
  status: ConnectionStatus;
  /**
   * Untranslated diagnostic text (`connecting…`, `invalid token`, `error 500`, ...).
   * @deprecated Branch on `status`; this text is kept until every app has switched.
   */
  msg: string;
}

export interface SessionState {
  token: string;
  connection: Connection;
}

const CONNECTING: Connection = { ok: false, status: 'connecting', msg: 'connecting…' };
const OFFLINE: Connection = { ok: false, status: 'offline', msg: 'offline' };

function answered(response: Response): Connection {
  const status = statusOfResponse(response.status, response.ok);
  const msg =
    status === 'invalid-token'
      ? 'invalid token'
      : status === 'connected'
        ? 'connected'
        : `error ${response.status}`;
  return { ok: response.ok, status, msg };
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

  async request(boundary: string, path: string, options: RequestInit = {}): Promise<Response> {
    const token = this.state.token;
    const hash = path.indexOf('#');
    const resource = hash < 0 ? path : path.slice(0, hash);
    const fragment = hash < 0 ? '' : path.slice(hash);
    const query = resource.indexOf('?');
    const params = new URLSearchParams(query < 0 ? '' : resource.slice(query + 1));
    const url =
      boundary && boundary !== 'base' && !params.has('boundary')
        ? resource + (query < 0 ? '?' : '&') + `boundary=${encodeURIComponent(boundary)}` + fragment
        : path;
    const headers = new Headers(options.headers);
    if (!headers.has('Authorization')) headers.set('Authorization', `Bearer ${token}`);
    if (options.body && !headers.has('Content-Type'))
      headers.set('Content-Type', 'application/json');
    try {
      const response = await this.send(url, { ...options, headers });
      if (token === this.state.token && !options.signal?.aborted) {
        this.publish({ token, connection: answered(response) });
      }
      return response;
    } catch (error) {
      if (token === this.state.token && !options.signal?.aborted) {
        this.publish({ token, connection: OFFLINE });
      }
      throw error;
    }
  }

  private publish(state: SessionState) {
    this.state = state;
    for (const listener of this.listeners) listener();
  }
}
