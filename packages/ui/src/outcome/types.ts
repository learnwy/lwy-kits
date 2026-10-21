/** A parse or computation result: the value, or a message that says what to fix. */
export type Outcome<T> = { ok: true; value: T } | { ok: false; error: string };

/** A validation result before it is worded: the value, or the first problem found. */
export type Checked<T, P> = { ok: true; value: T } | { ok: false; problem: P };
