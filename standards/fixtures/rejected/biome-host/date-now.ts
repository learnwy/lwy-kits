// Rejected fixture: the ambient clock (the no-ambient-clock plugin); inject `useClock()`.
// rejects: plugin no-ambient-clock
export function stamp(): number {
  return Date.now();
}
