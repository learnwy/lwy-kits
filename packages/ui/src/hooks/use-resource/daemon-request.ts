// One way to read a daemon JSON answer: success is the parsed body, every failure a typed
// `DaemonRequestError` whose `daemon` the caller branches on and words through a catalog.
import { type DaemonError, DaemonRequestError, readDaemonError } from '@learnwy/host';
import type { ApiOptions } from '#ui/hooks/use-api';

/** A session request function, as `useApi` returns it. */
export type ApiRequest = (path: string, options?: ApiOptions) => Promise<Response>;

/**
 * The `check` the kit sets on a failure it derived without a daemon answer: no response
 * (`network`), a success whose body is not JSON (`response-format`), or an error thrown by the
 * caller's own code (`client`).
 */
export type ClientCheck = 'network' | 'response-format' | 'client';

function clientFailure(check: ClientCheck, status: number, message: string, detail?: string) {
  const failure: DaemonError = {
    code: check === 'network' ? 'unavailable' : 'internal',
    message,
    status,
    check,
  };
  if (detail) failure.detail = detail;
  return new DaemonRequestError(failure);
}

/** Any thrown value as a `DaemonRequestError`; one already typed is returned as it is. */
export function asDaemonRequestError(error: unknown): DaemonRequestError {
  // By name too: a second copy of `@learnwy/host` in a bundle has its own class.
  if (
    error instanceof DaemonRequestError ||
    (error instanceof Error && error.name === 'DaemonRequestError' && 'daemon' in error)
  )
    return error as DaemonRequestError;
  return clientFailure('client', 0, 'the request failed in the page', String(error));
}

/**
 * Like {@link requestJson} but also returns the raw `Response`, so a caller can read response
 * headers (for example the records `ETag`) without re-issuing the request. The body is consumed
 * exactly as `requestJson` consumes it.
 */
export async function requestJsonDetailed<T>(
  api: ApiRequest,
  path: string,
  init: ApiOptions = {},
): Promise<{ data: T; response: Response }> {
  let response: Response;
  try {
    response = await api(path, init);
  } catch (error) {
    if (init.signal?.aborted) throw error;
    throw clientFailure('network', 0, 'no response from the service');
  }
  const text = await response.text().catch(() => '');
  if (!response.ok) throw new DaemonRequestError(readDaemonError(response.status, text));
  if (response.status === 204 || !text.trim()) return { data: undefined as T, response };
  try {
    return { data: JSON.parse(text) as T, response };
  } catch {
    throw clientFailure(
      'response-format',
      response.status,
      'the response is not JSON',
      text.trim(),
    );
  }
}

/**
 * Sends `path` through `api` and reads the JSON answer. A 204 or an empty success body
 * resolves `undefined`. Throws a `DaemonRequestError` for a refusal (the daemon's body), no
 * response (`check: 'network'`), or a success whose body is not JSON (`check:
 * 'response-format'`). An abort rejects with the abort as it is, for the caller to ignore.
 */
export async function requestJson<T>(
  api: ApiRequest,
  path: string,
  init: ApiOptions = {},
): Promise<T> {
  return (await requestJsonDetailed<T>(api, path, init)).data;
}

/** `requestJson` with a JSON body: `sendJson(api, 'POST', '/api/feature', body)`. */
export function sendJson<T>(
  api: ApiRequest,
  method: 'POST' | 'PUT' | 'PATCH' | 'DELETE',
  path: string,
  body?: unknown,
  init: Omit<ApiOptions, 'method' | 'body'> = {},
): Promise<T> {
  return requestJson<T>(api, path, {
    ...init,
    method,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
}
