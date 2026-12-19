// Type guards for values read from outside the program (a stored draft, an imported file, a
// daemon answer), before their fields are checked one by one.

/**
 * Whether `value` is an object with named fields: not `null` and not an array, the shape
 * `JSON.parse` gives for `{…}`. Its fields are still `unknown` and need their own checks.
 */
export function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}
