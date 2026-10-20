// The wording of a failed request, from the `request-failure.strings.json` catalog. Callers
// branch on the typed `DaemonError`; this is only the sentence a page shows for it.
import { useCallback } from 'react';
import type { DaemonError, ErrorCode } from '@learnwy/host';
import { type Locale, translate } from '@learnwy/presentation';
import { HOST_TOKEN, useApiSession } from '#ui/hooks/use-api';
import { useI18n } from '#ui/hooks/use-i18n';
import { requestFailureMessages } from './request-failure.strings';

/**
 * The catalog sentence for each daemon refusal class, the same wording as the Apple apps'
 * `UserFacingError`. A `Record` over `ErrorCode`, so a new code fails the type check until it
 * has a sentence here and in the catalog.
 */
const codeMessages: Readonly<Record<ErrorCode, keyof typeof requestFailureMessages>> = {
  bad_request: 'The daemon refused the request as invalid.',
  unauthorized: 'The daemon did not accept this connection’s token.',
  forbidden: 'This connection may not perform this action.',
  not_found: 'The daemon could not find what was requested.',
  conflict: 'The current state does not allow this action.',
  payload_too_large: 'The request is larger than the daemon accepts.',
  unsupported: 'This daemon or host does not support this action.',
  internal: 'The daemon failed while handling the request.',
  upstream: 'A service the daemon relies on did not answer correctly.',
  unavailable: 'A service the daemon needs is unavailable right now.',
  timeout: 'The daemon ran out of time handling the request.',
};

/** The sentence for a refusal class in `locale`: what `code` means, without the status. */
export function errorCodeMessage(locale: Locale, code: ErrorCode): string {
  return translate(locale, requestFailureMessages, codeMessages[code]);
}

/** `errorCodeMessage` in the page's language: `(code) => sentence`. */
export function useErrorCodeMessage(): (code: ErrorCode) => string {
  const { locale } = useI18n(requestFailureMessages);
  return useCallback((code: ErrorCode) => errorCodeMessage(locale, code), [locale]);
}

/** `requestFailureMessage` in the page's language and session: `(failure) => sentence`. */
export function useRequestFailureMessage(): (failure: DaemonError) => string {
  const { locale } = useI18n(requestFailureMessages);
  // Under a native host the page holds no token, so the daemon-token hint does not apply.
  const hosted = useApiSession().token === HOST_TOKEN;
  return useCallback(
    (failure: DaemonError) => requestFailureMessage(locale, failure, hosted),
    [locale, hosted],
  );
}

/**
 * The sentence for `failure` in `locale`. `hosted` is true under a native host, where the page
 * holds no token and a refusal means the app's connection, not a token the person can paste.
 * A failure without a daemon answer reads as what went wrong in the page; a refusal reads as
 * its status and the sentence for its `ErrorCode`.
 */
export function requestFailureMessage(
  locale: Locale,
  failure: DaemonError,
  hosted: boolean,
): string {
  const t = (key: keyof typeof requestFailureMessages) =>
    translate(locale, requestFailureMessages, key);
  if (failure.check === 'network') return t('Unable to connect. Check the service and try again.');
  if (failure.check === 'response-format') return t('The service returned an invalid response.');
  if (failure.check === 'client') return t('Something went wrong on this page. Try again.');
  if (failure.code === 'unauthorized')
    return hosted
      ? t("The app's access to this page was refused. Reconnect in the app's connection settings.")
      : t('Invalid token. Update the daemon token to retry.');
  return translate(locale, requestFailureMessages, 'Request failed ({status}): {reason}', {
    status: failure.status,
    reason: errorCodeMessage(locale, failure.code),
  });
}
