/** A parse or computation result: the value, or a message that says what to fix. */
export type Outcome<T> = { ok: true; value: T } | { ok: false; error: string };
