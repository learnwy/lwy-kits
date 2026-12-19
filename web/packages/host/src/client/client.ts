import { type DaemonError, DaemonRequestError, readDaemonError } from '#host/daemon-error';
import { hasNativeHost, isFramed, pageHost } from '#host/transport/browser';

/** Options accepted by {@link DaemonTransport} and the JSON helpers. */
export interface DaemonRequestOptions extends RequestInit {
  /**
   * Leave any higher-level session connection indicator untouched when this request fails or
   * succeeds (for example optional telemetry or background probes).
   */
  ignoreConnectionStatus?: boolean;
}

/** Framework-free transport signature shared by `fetch`, `pageHost`, and React `useApi`. */
export type DaemonTransport = (path: string, options?: DaemonRequestOptions) => Promise<Response>;

/**
 * The `check` slug synthesized on the client when no daemon `ErrorBody` could be read:
 * - `network` — transport threw before returning a response, or the page runs standalone offline;
 * - `response-format` — a 2xx response body was not valid JSON;
 * - `client` — non-daemon exception wrapped via {@link asDaemonRequestError}.
 */
export type ClientCheck = 'network' | 'response-format' | 'client';

/** HTTP statuses that the Fetch specification forbids constructing a `Response` body for. */
const NULL_BODY_STATUSES = new Set([101, 103, 204, 205, 304]);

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

/** Coerces any thrown value into a {@link DaemonRequestError}, preserving an existing instance. */
export function asDaemonRequestError(error: unknown): DaemonRequestError {
  if (
    error instanceof DaemonRequestError ||
    (error instanceof Error && error.name === 'DaemonRequestError' && 'daemon' in error)
  ) {
    return error as DaemonRequestError;
  }
  return clientFailure('client', 0, 'the request failed in the page', String(error));
}

/**
 * Builds a framework-free {@link DaemonTransport} for pages or workers outside React:
 * - When `standalone` is `true`, rejects immediately with a typed offline `DaemonRequestError`.
 * - Inside a native WebKit shell or an `lwy.host.v1` iframe, routes requests through `pageHost()`.
 * - Otherwise delegates to `fetchImpl` (defaulting to global `fetch`).
 */
export function createDaemonTransport(
  options: { standalone?: boolean; fetchImpl?: typeof fetch } = {},
): DaemonTransport {
  return async (path: string, init: DaemonRequestOptions = {}) => {
    if (options.standalone) {
      throw clientFailure('network', 0, 'standalone page has no daemon connection');
    }
    const { ignoreConnectionStatus: _ignored, ...requestInit } = init;
    const headersObj = new Headers(requestInit.headers);
    if (typeof requestInit.body === 'string' && !headersObj.has('Content-Type')) {
      headersObj.set('Content-Type', 'application/json');
    }
    if (!options.fetchImpl && (hasNativeHost() || isFramed())) {
      const host = pageHost();
      if (!host) {
        throw clientFailure('network', 0, 'host bridge is unavailable');
      }
      const headers: Record<string, string> = {};
      headersObj.forEach((value, key) => {
        if (key.toLowerCase() !== 'authorization') headers[key] = value;
      });
      const result = await host.call(
        path,
        {
          method: requestInit.method ?? 'GET',
          headers,
          body: typeof requestInit.body === 'string' ? requestInit.body : undefined,
        },
        { signal: requestInit.signal ?? undefined },
      );
      const body = NULL_BODY_STATUSES.has(result.status) ? null : result.body;
      return new Response(body, { status: result.status, headers: result.headers });
    }
    const send = options.fetchImpl ?? fetch;
    return send(path, { ...requestInit, headers: headersObj });
  };
}

/**
 * Sends `path` through `transport` and returns both the decoded JSON payload and raw `Response`
 * (for reading headers such as `ETag`). Throws {@link DaemonRequestError} on any non-2xx status,
 * transport failure, or malformed JSON body; rethrows an aborted signal error unchanged.
 */
export async function requestJsonDetailed<T>(
  transport: DaemonTransport,
  path: string,
  init: DaemonRequestOptions = {},
): Promise<{ data: T; response: Response }> {
  let response: Response;
  try {
    response = await transport(path, init);
  } catch (error) {
    if (init.signal?.aborted) throw error;
    if (error instanceof DaemonRequestError) throw error;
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
 * Sends `path` through `transport` and decodes its JSON body (`undefined` for 204 / empty 2xx).
 * Every non-abort failure throws a typed {@link DaemonRequestError}.
 */
export async function requestJson<T>(
  transport: DaemonTransport,
  path: string,
  init: DaemonRequestOptions = {},
): Promise<T> {
  return (await requestJsonDetailed<T>(transport, path, init)).data;
}

/** Sends a JSON mutation (`POST`, `PUT`, `PATCH`, or `DELETE`) through {@link requestJson}. */
export function sendJson<T>(
  transport: DaemonTransport,
  method: 'POST' | 'PUT' | 'PATCH' | 'DELETE',
  path: string,
  body?: unknown,
  init: Omit<DaemonRequestOptions, 'method' | 'body'> = {},
): Promise<T> {
  return requestJson<T>(transport, path, {
    ...init,
    method,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
}
