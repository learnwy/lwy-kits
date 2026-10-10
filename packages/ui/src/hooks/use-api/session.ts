export interface SessionState {
  token: string;
  connection: { ok: boolean; msg: string };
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
    this.state = { token, connection: { ok: false, msg: 'connecting…' } };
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
    this.publish({ token, connection: { ok: false, msg: 'connecting…' } });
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
        this.publish({
          token,
          connection: {
            ok: response.ok,
            msg:
              response.status === 401
                ? 'invalid token'
                : response.ok
                  ? 'connected'
                  : `error ${response.status}`,
          },
        });
      }
      return response;
    } catch (error) {
      if (token === this.state.token && !options.signal?.aborted) {
        this.publish({ token, connection: { ok: false, msg: 'offline' } });
      }
      throw error;
    }
  }

  private publish(state: SessionState) {
    this.state = state;
    for (const listener of this.listeners) listener();
  }
}
