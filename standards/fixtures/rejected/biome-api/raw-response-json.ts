// Rejected fixture: raw `response.json()` decoding (the no-untyped-api-call plugin).
// rejects: plugin no-untyped-api-call
export async function readRawJson(response: Response): Promise<unknown> {
  return response.json();
}
