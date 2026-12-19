import { fail, ok } from './outcome';
import type { Checked, Outcome } from './types';

/**
 * Reads JSON `text` and checks it: `check` validates the parsed value or names its first
 * `problem`, and `say` turns a problem into the sentence that says what to fix. Text that is not
 * JSON at all is the `notJson` problem.
 */
export function readJson<T, P>(
  text: string,
  check: (value: unknown) => Checked<T, P>,
  say: (problem: P) => string,
  notJson: P,
): Outcome<T> {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return fail(say(notJson));
  }
  const checked = check(parsed);
  return checked.ok ? ok(checked.value) : fail(say(checked.problem));
}
