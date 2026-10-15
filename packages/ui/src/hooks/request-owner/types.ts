/** What became of one owned request. `error` is what the request threw, for the caller to type. */
export type OwnedResult<T> =
  | { status: 'loaded'; value: T }
  | { status: 'failed'; error: unknown }
  | { status: 'cancelled' };

export interface RequestOwner {
  /** Run `request`, superseding the one in flight; only the latest resolves `loaded`/`failed`. */
  run<T>(request: (signal: AbortSignal) => Promise<T>): Promise<OwnedResult<T>>;
  /** Abort the request in flight; it resolves `cancelled`. */
  cancel(): void;
}
