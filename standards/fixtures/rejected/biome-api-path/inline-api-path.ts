// Rejected fixture: inline `/api/…` path outside the `*-api` module (no-inline-api-path).
// rejects: plugin no-inline-api-path
export function hardcodedEndpoint(): string {
  return '/api/items';
}
