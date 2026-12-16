// The session's connection status as a typed value, and its wording from the
// `connection-status.strings.json` catalog. Apps branch on the value, never on its text.
import { type Locale, translate } from '@learnwy/presentation';
import {
  connectionStatusMessages,
  type ConnectionStatusMessageKey,
} from './connection-status.strings';

/**
 * Where the session stands: `connecting` before the first answer for the current token,
 * `connected` on a success, `invalid-token` on a 401, `offline` when the request failed to
 * reach the service, and `service-error` on any other non-success status.
 */
export type ConnectionStatus =
  | 'connecting'
  | 'connected'
  | 'invalid-token'
  | 'offline'
  | 'service-error';

/** The status a response with this HTTP status leaves. */
export function statusOfResponse(httpStatus: number, ok: boolean): ConnectionStatus {
  if (httpStatus === 401) return 'invalid-token';
  return ok ? 'connected' : 'service-error';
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
