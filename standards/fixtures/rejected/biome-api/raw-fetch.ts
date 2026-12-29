// Rejected fixture: raw `fetch(...)` bypassing the shared session transport (no-untyped-api-call).
// rejects: plugin no-untyped-api-call
export function pingRawEndpoint(): Promise<Response> {
  return fetch('/api/health');
}
