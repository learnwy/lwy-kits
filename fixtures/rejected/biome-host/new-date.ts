// Rejected fixture: today from the ambient clock (the no-ambient-clock plugin); inject a clock.
export function today(): string {
  return new Date().toISOString().slice(0, 10);
}
