/**
 * One record collection of one boundary's data plane (`/api/records/<boundary>/<collection>`).
 * The page names both; the kit never names a boundary. A page's manifest must declare the same
 * prefix in its `api` list, or the scoped token refuses it.
 */
export interface RecordsScope {
  boundary: string;
  collection: string;
}

/**
 * Why records cannot be read or saved, in terms a page words for its own data: the page has no
 * daemon to ask (`standalone`), the daemon did not answer (`offline`), the boundary has no data
 * repository (`no-data-plane`, the route's `conflict`), the page may not reach the collection
 * (`forbidden`), the document is over the route's limit (`too-large`), the stored document is not
 * in a shape the page knows (`unreadable`), or any other refusal (`other`, worded by the kit).
 */
export type RecordsProblem =
  | 'standalone'
  | 'offline'
  | 'no-data-plane'
  | 'forbidden'
  | 'too-large'
  | 'unreadable'
  | 'other';

/**
 * One listed record: its key, its modification time (Unix milliseconds, `null` when the file
 * system reports none), and the parsed document, or why the document could not be parsed.
 */
export type RecordItem<T> =
  | { key: string; modified: number | null; value: T; problem: null }
  | { key: string; modified: number | null; value: null; problem: string };

/** A collection as a page renders it. */
export interface RecordCollection<T> {
  /**
   * `standalone` when there is no scope (nothing is asked); `ready` once the listing and every
   * listed record have been read, and while a later read runs or fails (the last entries stay,
   * `problem` says why they may be out of date); `failed` when nothing could be read yet;
   * `loading` before that.
   */
  status: 'standalone' | 'loading' | 'ready' | 'failed';
  /** The records last read, sorted by key; parse failures included, with their `problem`. */
  entries: RecordItem<T>[];
  /** The daemon's listing bound cut the collection short. */
  truncated: boolean;
  problem: RecordsProblem | null;
  /** The kit's sentence for an `other` problem, else `null`. */
  message: string | null;
  /** Reads the listing again (and each record whose modification time changed). */
  refetch(): void;
}

/** One record as a page renders it. */
export interface RecordRead<T> {
  /**
   * `none` when there is no scope or key (nothing is asked); `ready` with the parsed document,
   * or with `value: null` when there is no record yet; `failed` with a `problem` (`unreadable`
   * when the stored document does not parse; `message` is then the parse error).
   */
  status: 'none' | 'loading' | 'ready' | 'failed';
  value: T | null;
  problem: RecordsProblem | null;
  /** The kit's sentence for an `other` problem, or the parse error for `unreadable`. */
  message: string | null;
  refetch(): void;
}

/** One write of {@link useRecordWrite}: the document to store under `key`, or `null` to delete. */
export interface RecordWrite {
  key: string;
  document: unknown | null;
}

/** What {@link updateRecord}'s `change` returns: the document to store and the page's result. */
export interface RecordUpdate<R> {
  document: unknown;
  result: R;
}
