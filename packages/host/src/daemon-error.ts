import { type ErrorBody, type ErrorCode, errorCodeValues } from './daemon-wire.generated';

/**
 * One failed daemon response in the shared vocabulary: the daemon's {@link ErrorBody} when it
 * sent one, otherwise a code derived from the HTTP status. Clients branch on `code` and choose
 * their own wording; `message` is a developer sentence, never parsed.
 */
export interface DaemonError extends ErrorBody {
  /** The HTTP status of the response (0 when no response arrived). */
  status: number;
}

/** The HTTP status each code is sent with, as the daemon's `ErrorCode::status` defines it. */
export const errorCodeStatus: Readonly<Record<ErrorCode, number>> = {
  bad_request: 400,
  unauthorized: 401,
  forbidden: 403,
  not_found: 404,
  conflict: 409,
  payload_too_large: 413,
  rate_limited: 429,
  unsupported: 501,
  internal: 500,
  upstream: 502,
  unavailable: 503,
  timeout: 504,
};

/** Whether `value` is one of the contract's error codes. */
export function isErrorCode(value: unknown): value is ErrorCode {
  return typeof value === 'string' && (errorCodeValues as readonly string[]).includes(value);
}

/**
 * The code for a status without a body, as `ErrorCode::for_status` decides it: the code sent
 * with exactly that status, else `bad_request` for another 4xx and `internal` otherwise.
 */
export function errorCodeForStatus(status: number): ErrorCode {
  const exact = errorCodeValues.find((code) => errorCodeStatus[code] === status);
  if (exact) return exact;
  return status >= 400 && status < 500 ? 'bad_request' : 'internal';
}

const optionalText = (value: unknown) => (typeof value === 'string' ? value : undefined);

function errorBody(value: unknown): ErrorBody | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const body = value as Record<string, unknown>;
  if (!isErrorCode(body.code) || typeof body.message !== 'string') return undefined;
  const out: ErrorBody = { code: body.code, message: body.message };
  const check = optionalText(body.check);
  const detail = optionalText(body.detail);
  const fix = optionalText(body.fix);
  if (check !== undefined) out.check = check;
  if (detail !== undefined) out.detail = detail;
  if (fix !== undefined) out.fix = fix;
  return out;
}

/**
 * Reads a failed daemon response. `body` is the response text or its parsed JSON. A valid
 * {@link ErrorBody} is kept as sent; anything else (a body relayed from a boundary service, an
 * empty body) falls back to the status's code, with non-empty text kept as `detail`.
 */
export function readDaemonError(status: number, body: unknown): DaemonError {
  let value = body;
  if (typeof body === 'string') {
    try {
      value = JSON.parse(body);
    } catch {
      value = undefined;
    }
  }
  const parsed = errorBody(value);
  if (parsed) return { ...parsed, status };
  const fallback: DaemonError = {
    code: errorCodeForStatus(status),
    message: `HTTP ${status}`,
    status,
  };
  const text = typeof body === 'string' ? body.trim() : '';
  if (text) fallback.detail = text;
  return fallback;
}

/** An `Error` carrying a {@link DaemonError}, for code that reports failures by throwing. */
export class DaemonRequestError extends Error {
  readonly daemon: DaemonError;

  /** `context` names the operation that failed and prefixes the message. */
  constructor(daemon: DaemonError, context?: string) {
    const reason = `${daemon.message} (${daemon.code}, HTTP ${daemon.status})`;
    super(context ? `${context}: ${reason}` : reason);
    this.name = 'DaemonRequestError';
    this.daemon = daemon;
  }
}

/**
 * Structural check matching either `RecordConflictError` or a `DaemonRequestError` reporting an
 * `If-Match` optimistic-concurrency mismatch (`code: 'conflict'`, `check: 'if-match'`).
 */
export function isOptimisticConflictError(error: unknown): boolean {
  if (typeof error !== 'object' || error === null) return false;
  const maybe = error as { name?: unknown; daemon?: { code?: unknown; check?: unknown } };
  if (maybe.name === 'RecordConflictError') return true;
  return maybe.daemon?.code === 'conflict' && maybe.daemon?.check === 'if-match';
}

/**
 * Structural check for a transient network / daemon-unavailable failure where local-first sync
 * queues should retry later rather than surfacing a hard validation error.
 */
export function isTransientOfflineError(error: unknown): boolean {
  if (typeof error !== 'object' || error === null) return false;
  const maybe = error as { daemon?: { check?: unknown; code?: unknown } };
  return maybe.daemon?.check === 'network' || maybe.daemon?.code === 'unavailable';
}
