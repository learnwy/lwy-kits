import type { ScopedToken } from '@learnwy/host';
import { ApiSession, HOST_TOKEN, type PageStore } from '@learnwy/ui';

/** Refresh a scoped token 30 seconds before its reported TTL expires. */
const REFRESH_LEAD_MS = 30_000;

function resolveRequestUrl(input: RequestInfo | URL): string {
  if (typeof input === 'string') return input;
  if (input instanceof URL) return input.href;
  return input.url;
}

export interface ScopedSessionInit {
  /** Extension id matching `extension.toml` `[extension].id`. */
  extensionId: string;
  /** Host-owned callback that mints a scoped token (the plugin itself never holds the primary token). */
  mintToken: (signal?: AbortSignal) => Promise<ScopedToken>;
  /** Monotonic/wall clock source in milliseconds (`useClock().now`). */
  now: () => number;
  /** Underlying fetch implementation (defaults to `globalThis.fetch`). */
  fetchImpl?: typeof fetch;
}

export interface ScopedPluginCapabilities {
  apiSession: ApiSession;
  store: PageStore;
}

/**
 * Build an isolated {@link ApiSession} and {@link PageStore} for a same-tree Boundary plugin.
 * Every request strips caller `Authorization` headers, attaches the extension's minted scoped
 * token, and retries once with a fresh scoped token if the server responds `401`.
 */
export function createScopedPluginCapabilities({
  extensionId,
  mintToken,
  now,
  // biome-ignore lint/plugin: createScopedPluginCapabilities is @learnwy/plugin-sdk's scoped fetch transport owner
  fetchImpl = (...args) => fetch(...args),
}: ScopedSessionInit): ScopedPluginCapabilities {
  let cached: { token: string; refreshAt: number } | null = null;
  let pending: Promise<string> | null = null;

  const acquireToken = async (force: boolean, signal?: AbortSignal): Promise<string> => {
    if (!force && cached && now() < cached.refreshAt) {
      return cached.token;
    }
    if (!force && pending) {
      return pending;
    }
    const task = mintToken(signal)
      .then(({ token, expires_in }) => {
        cached = {
          token,
          refreshAt: now() + Math.max(0, expires_in * 1000 - REFRESH_LEAD_MS),
        };
        return token;
      })
      .finally(() => {
        pending = null;
      });
    pending = task;
    return task;
  };

  const scopedFetch: typeof fetch = async (input, init = {}) => {
    const url = resolveRequestUrl(input);
    const signal = init.signal ?? (input instanceof Request ? input.signal : undefined);

    const sendWith = async (bearer: string) => {
      const headers = new Headers(init.headers);
      headers.set('Authorization', `Bearer ${bearer}`);
      return fetchImpl(url, { ...init, headers });
    };

    const firstToken = await acquireToken(false, signal ?? undefined);
    const first = await sendWith(firstToken);
    if (first.status !== 401 || signal?.aborted) {
      return first;
    }
    cached = null;
    const retryToken = await acquireToken(true, signal ?? undefined);
    return sendWith(retryToken);
  };

  const apiSession = new ApiSession(
    HOST_TOKEN,
    () => {
      /* scoped tokens live in host closure memory only */
    },
    scopedFetch,
  );

  const storeBase = `/api/ext/${encodeURIComponent(extensionId)}/store`;
  const store: PageStore = {
    async get(key: string): Promise<unknown> {
      const res = await scopedFetch(`${storeBase}/${encodeURIComponent(key)}`, { method: 'GET' });
      if (res.status === 404) return undefined;
      if (!res.ok) throw new Error(`store.get(${key}) failed with HTTP ${res.status}`);
      return JSON.parse(await res.text()) as unknown;
    },
    async set(key: string, value: unknown): Promise<void> {
      const res = await scopedFetch(`${storeBase}/${encodeURIComponent(key)}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(value),
      });
      if (!res.ok) throw new Error(`store.set(${key}) failed with HTTP ${res.status}`);
    },
    async delete(key: string): Promise<void> {
      const res = await scopedFetch(`${storeBase}/${encodeURIComponent(key)}`, {
        method: 'DELETE',
      });
      if (!res.ok && res.status !== 404) {
        throw new Error(`store.delete(${key}) failed with HTTP ${res.status}`);
      }
    },
  };

  return { apiSession, store };
}
