// Rejected fixture: application code must not write to the console (suspicious/noConsole); a
// rejects: lint/suspicious/noConsole
// page shows its state in its UI, and Node scripts and tests are the only exemption.
export function report(total: number): number {
  console.log(`total ${total}`);
  return total;
}
