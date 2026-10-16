// Rejected fixture: the ambient clock (the no-ambient-clock plugin); inject `useClock()`.
export function stamp(): number {
  return Date.now();
}
