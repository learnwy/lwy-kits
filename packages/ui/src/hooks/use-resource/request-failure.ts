// The wording of a failed request, from the `request-failure.strings.json` catalog. Callers
// branch on the typed `DaemonError`; this is only the sentence a page shows for it.
import { useCallback } from 'react';
import type { DaemonError } from '@lwy/host';
import { type Locale, translate } from '@lwy/presentation';
import { HOST_TOKEN, useApiSession } from '../use-api';
import { useI18n } from '../use-i18n';
import { requestFailureMessages } from './request-failure.strings';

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
 */
export function requestFailureMessage(
  locale: Locale,
  failure: DaemonError,
  hosted: boolean,
): string {
  const t = (key: keyof typeof requestFailureMessages, status?: number) =>
    translate(locale, requestFailureMessages, key, status === undefined ? undefined : { status });
  if (failure.check === 'network') return t('Unable to connect. Check the service and try again.');
  if (failure.check === 'response-format') return t('The service returned an invalid response.');
  if (failure.check === 'client') return t('Something went wrong on this page. Try again.');
  if (failure.code === 'unauthorized')
    return hosted
      ? t("The app's access to this page was refused. Reconnect in the app's connection settings.")
      : t('Invalid token. Update the daemon token to retry.');
  return t('Request failed ({status}).', failure.status);
}
