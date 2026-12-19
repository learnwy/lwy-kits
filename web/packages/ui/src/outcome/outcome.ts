import type { Outcome } from './types';

/** A successful {@link Outcome} carrying `value`. */
export function ok<T>(value: T): Outcome<T> {
  return { ok: true, value };
}

/** A failed {@link Outcome} whose `error` says what to fix. */
export function fail<T>(error: string): Outcome<T> {
  return { ok: false, error };
}
