// Rejected fixture: the linter must report loose equality (suspicious/noDoubleEquals).
// rejects: lint/suspicious/noDoubleEquals
export function isZero(value: unknown): boolean {
  return value == 0;
}
