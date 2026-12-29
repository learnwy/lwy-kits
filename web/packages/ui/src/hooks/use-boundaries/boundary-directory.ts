// BoundaryDirectory — one shared read of /api/boundaries for every consumer of one request
// context. The request is injected, so the browser and a native host share the same lifecycle.
import type { BoundaryList, BoundaryRef } from './types';

export const BASE_ONLY: BoundaryRef[] = [{ boundary: 'base', edition: 'oss' }];

/** Translates the daemon's `[{ id, edition }]` rows; duplicates and rows without an id drop. */
export function parseBoundaries(rows: unknown): BoundaryRef[] {
  if (!Array.isArray(rows)) throw new TypeError('boundaries: expected an array');
  const seen = new Set<string>();
  const out: BoundaryRef[] = [];
  for (const row of rows as { id?: unknown; edition?: unknown }[]) {
    const id = row?.id;
    if (typeof id !== 'string' || !id || seen.has(id)) continue;
    seen.add(id);
    const edition = typeof row.edition === 'string' && row.edition ? row.edition : 'oss';
    out.push({ boundary: id, edition });
  }
  return out.length ? out : BASE_ONLY;
}

export class BoundaryDirectory {
  private state: BoundaryList;
  private readonly listeners = new Set<() => void>();
  private readonly load: () => Promise<Response>;
  /** Identifies the current read; a settled read from an older generation is discarded. */
  private generation = 0;
  private inFlight = false;

  /** `placeholder` is the list shown while loading, e.g. the previous context's list. */
  constructor(load: () => Promise<Response>, placeholder: BoundaryRef[] = BASE_ONLY) {
    this.load = load;
    this.state = { status: 'loading', boundaries: placeholder };
  }

  snapshot = () => this.state;
  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  /**
   * Starts the first read unless one is in flight or has settled. A failed read is NOT retried
   * here: a consumer that mounts while the list is in `error` (a page the shell holds until the
   * list settles) would otherwise start a read, see `loading`, unmount, and mount again on the
   * failure, a request loop. `retry()` reads again on a person's request.
   */
  ensure(): void {
    if (this.inFlight || this.state.status !== 'loading') return;
    this.read();
  }

  /** Reads again after a failure (a Retry button); does nothing while a read is in flight. */
  retry(): void {
    if (this.inFlight) return;
    this.read();
  }

  /** Forgets the settled list (e.g. after a reconnect) and reads again while anyone listens. */
  invalidate(): void {
    this.generation += 1;
    this.inFlight = false;
    if (this.state.status !== 'loading') {
      this.publish({ status: 'loading', boundaries: this.state.boundaries });
    }
    if (this.listeners.size) this.read();
  }

  private read() {
    const generation = ++this.generation;
    this.inFlight = true;
    if (this.state.status !== 'loading') {
      this.publish({ status: 'loading', boundaries: this.state.boundaries });
    }
    this.load()
      .then(async (response) => {
        if (!response.ok) throw new Error(`boundaries: HTTP ${response.status}`);
        return parseBoundaries(JSON.parse(await response.text()) as unknown);
      })
      .then(
        (boundaries) => this.settle(generation, { status: 'ready', boundaries }),
        () => this.settle(generation, { status: 'error', boundaries: this.state.boundaries }),
      );
  }

  private settle(generation: number, state: BoundaryList) {
    if (generation !== this.generation) return;
    this.inFlight = false;
    this.publish(state);
  }

  private publish(state: BoundaryList) {
    this.state = state;
    for (const listener of this.listeners) listener();
  }
}
