// The wording of a failed request, from the `request-failure.strings.json` catalog. Callers
// branch on the typed `DaemonError`; this is only the sentence a page shows for it.
import { useCallback } from 'react';
import type { DaemonError, ErrorCode } from '@learnwy/host';
import { type Locale, translate } from '@learnwy/presentation';
import { HOST_TOKEN, useApiSession } from '#ui/hooks/use-api';
import { useI18n } from '#ui/hooks/use-i18n';
import { requestFailureMessages, type RequestFailureMessageKey } from './request-failure.strings';

/**
 * The catalog sentence for each daemon refusal class, the same wording as the Apple apps'
 * `UserFacingError`. A `Record` over `ErrorCode`, so a new code fails the type check until it
 * has a sentence here and in the catalog.
 */
const codeMessages = {
  bad_request: 'requestFailure.code-bad-request',
  unauthorized: 'requestFailure.code-unauthorized',
  forbidden: 'requestFailure.code-forbidden',
  not_found: 'requestFailure.code-not-found',
  conflict: 'requestFailure.code-conflict',
  payload_too_large: 'requestFailure.code-payload-too-large',
  rate_limited: 'requestFailure.code-rate-limited',
  unsupported: 'requestFailure.code-unsupported',
  internal: 'requestFailure.code-internal',
  upstream: 'requestFailure.code-upstream',
  unavailable: 'requestFailure.code-unavailable',
  timeout: 'requestFailure.code-timeout',
} as const satisfies Readonly<Record<ErrorCode, RequestFailureMessageKey>>;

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
  if (failure.check === 'network') return t('requestFailure.offline');
  if (failure.check === 'response-format') return t('requestFailure.invalid-response');
  if (failure.check === 'client') return t('requestFailure.page-error');
  if (failure.code === 'unauthorized')
    return hosted ? t('requestFailure.host-refused') : t('requestFailure.invalid-token');
  return translate(locale, requestFailureMessages, 'requestFailure.request-failed', {
    status: failure.status,
    reason: errorCodeMessage(locale, failure.code),
  });
}
