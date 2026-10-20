// The session's connection status as a typed value, and its wording from the
// `connection-status.strings.json` catalog. Apps branch on the value, never on its text.
import { type Locale, translate } from '@learnwy/presentation';
import {
  connectionStatusMessages,
  connectionStatusMessagesById,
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

// Every status has wording: a status without a catalog entry fails type-checking here.
const statusText: Readonly<Record<ConnectionStatus, keyof typeof connectionStatusMessages>> =
  connectionStatusMessagesById;

/** The status's wording in `locale` (`Connecting…`, `Invalid token`, ...). */
export function connectionStatusLabel(locale: Locale, status: ConnectionStatus): string {
  return translate(locale, connectionStatusMessages, statusText[status]);
}
