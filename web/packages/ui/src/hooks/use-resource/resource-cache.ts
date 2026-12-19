// The last answer of each read in this document, so revisiting a page shows it at once while
// the read runs again. Memory only: never written to browser storage, gone on reload, and
// emptied when the session's token changes, so one credential never sees another's answers.

/** How many answers the cache keeps; the least recently stored goes first. */
export const RESOURCE_CACHE_LIMIT = 200;

export interface ResourceCache {
  /** The answer stored for `boundary` and `path` under `session`, or `undefined`. */
  get(session: string, boundary: string, path: string): unknown;
  /** Stores the answer for `boundary` and `path` under `session`. */
  set(session: string, boundary: string, path: string, data: unknown): void;
  /** Forgets every answer. */
  clear(): void;
}

export function createResourceCache(limit = RESOURCE_CACHE_LIMIT): ResourceCache {
  const answers = new Map<string, unknown>();
  let owner: string | null = null;
  /** Empties the cache when it is used under another session than the one that filled it. */
  const enter = (session: string) => {
    if (owner === session) return;
    answers.clear();
    owner = session;
  };
  const key = (boundary: string, path: string) => `${boundary}\u0000${path}`;
  return {
    get(session, boundary, path) {
      enter(session);
      return answers.get(key(boundary, path));
    },
    set(session, boundary, path, data) {
      enter(session);
      const at = key(boundary, path);
      answers.delete(at);
      answers.set(at, data);
      if (answers.size > limit) {
        const oldest = answers.keys().next().value;
        if (oldest !== undefined) answers.delete(oldest);
      }
    },
    clear() {
      answers.clear();
      owner = null;
    },
  };
}

/** The document's cache, which `useResource` reads and fills. */
export const resourceCache: ResourceCache = createResourceCache();
