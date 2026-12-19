// Rejected fixture: a silent empty catch block swallows errors without telemetry or handling.
// rejects: lint/suspicious/noEmptyBlockStatements
export function swallow(work: () => void): void {
  try {
    work();
  } catch {}
}
