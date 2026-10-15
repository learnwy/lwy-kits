// The mounted resources of a document, so a write can ask every read of a path to fetch again
// instead of each page cache-busting its own URL.

/** Which resources to refetch: one exact path, or every path under a prefix. */
export type ResourceMatch = string | { prefix: string };

/** One mounted read: its request path (with query) and how to fetch it again. */
export interface ResourceEntry {
  path: string;
  refetch(): void;
}

export interface ResourceRegistry {
  /** Track `entry` until the returned function is called. */
  register(entry: ResourceEntry): () => void;
  /** Refetch every mounted resource that `match` selects; returns how many were asked. */
  invalidate(match: ResourceMatch): number;
}

/** The path without its query or fragment. */
const route = (path: string) => path.split(/[?#]/, 1)[0] ?? path;

/**
 * Whether `match` selects `path`. An exact match compares whole paths, or routes when `match`
 * has no query; a prefix compares the start of the route.
 */
export function resourceMatches(match: ResourceMatch, path: string): boolean {
  if (typeof match !== 'string') return route(path).startsWith(match.prefix);
  return /[?#]/.test(match) ? path === match : route(path) === match;
}

export function createResourceRegistry(): ResourceRegistry {
  const entries = new Set<ResourceEntry>();
  return {
    register(entry) {
      entries.add(entry);
      return () => {
        entries.delete(entry);
      };
    },
    invalidate(match) {
      const selected = [...entries].filter((entry) => resourceMatches(match, entry.path));
      for (const entry of selected) entry.refetch();
      return selected.length;
    },
  };
}

/** The document's registry, which `useResource` registers with. */
export const resourceRegistry: ResourceRegistry = createResourceRegistry();

/**
 * Refetch every mounted `useResource` read of `match`: `invalidate('/api/feature/registry')`,
 * or `invalidate({ prefix: '/api/feature' })`. Returns how many reads were asked.
 */
export function invalidate(match: ResourceMatch): number {
  return resourceRegistry.invalidate(match);
}
