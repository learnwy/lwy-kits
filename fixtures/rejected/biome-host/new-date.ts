// Rejected fixture: today from the ambient clock (the no-ambient-clock plugin); inject a clock.
// rejects: plugin no-ambient-clock
export function today(): string {
  return new Date().toISOString().slice(0, 10);
}
