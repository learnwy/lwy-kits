export interface BoundaryRef {
  /** boundary id, e.g. `base` / `work` / `self`. */
  boundary: string;
  /** edition tag, e.g. `oss` / `internal` / `personal` (used for the entities API path). */
  edition: string;
}

/**
 * Where the boundary list stands: `loading` until the daemon's list arrives, `ready` once it has,
 * `error` when the read failed (the list then stays the placeholder or last known list).
 */
export type BoundaryListStatus = 'loading' | 'ready' | 'error';

export interface BoundaryList {
  status: BoundaryListStatus;
  /**
   * `ready`: the daemon's list. `loading` and `error`: the last known list, initially the base
   * boundary alone, so a caller that chooses a boundary from it waits for `ready`.
   */
  boundaries: BoundaryRef[];
}
