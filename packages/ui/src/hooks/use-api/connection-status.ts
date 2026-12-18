// The session's connection status as a typed value, and its wording from the
// `connection-status.strings.json` catalog. Apps branch on the value, never on its text.
import { type Locale, translate } from '@learnwy/presentation';
import {
  connectionStatusMessages,
  type ConnectionStatusMessageKey,
} from './connection-status.strings';

/**
 * Where the session stands: `connecting` before the first answer for the current token,
 * `connected` when the daemon answered and accepted the session (2xx, 3xx, 4xx other than 401,
 * or single-route upstream/capability statuses 501/502/504), `invalid-token` on a 401,
 * `offline` when the request failed to reach the service, and `service-error` on a core daemon
 * server error (such as 500 or 503).
 */
export type ConnectionStatus =
  | 'connecting'
  | 'connected'
  | 'invalid-token'
  | 'offline'
  | 'service-error';

/**
 * The session connection status a response with this HTTP status leaves.
 *
 * A 401 rejects the session credential (`invalid-token`). Every 2xx/3xx, non-401 4xx, and
 * single-route upstream/capability status (501, 502, 504) proves the daemon itself answered and
 * authenticated the session (`connected`); only core daemon 5xx errors (500, 503, or other
 * unrecognized failure statuses) degrade the session to `service-error`.
 */
export function statusOfResponse(httpStatus: number, ok: boolean): ConnectionStatus {
  if (httpStatus === 401) return 'invalid-token';
  if (
    ok ||
    (httpStatus >= 200 && httpStatus < 500) ||
    httpStatus === 501 ||
    httpStatus === 502 ||
    httpStatus === 504
  ) {
    return 'connected';
  }
  return 'service-error';
}

// Every status has wording: a status without a catalog id fails type-checking here. The catalog
// keys are the logical status ids prefixed by the module name.
const statusText = {
  connecting: 'connectionStatus.connecting',
  connected: 'connectionStatus.connected',
  'invalid-token': 'connectionStatus.invalid-token',
  offline: 'connectionStatus.offline',
  'service-error': 'connectionStatus.service-error',
} as const satisfies Readonly<Record<ConnectionStatus, ConnectionStatusMessageKey>>;

/** The status's wording in `locale` (`Connecting…`, `Invalid token`, ...). */
export function connectionStatusLabel(locale: Locale, status: ConnectionStatus): string {
  return translate(locale, connectionStatusMessages, statusText[status]);
}
