// Client error capture and its report to the daemon (lwy arch/15). A report names only the
// failure's kind, the page id, and whether the page is hosted: never the message, stack, URL, or
// anything else the error carries, so nothing typed or shown in the page can reach the record.

/** The route that records client errors. */
export const CLIENT_DIAGNOSTICS_PATH = '/api/diagnostics/client';

/** How a page failed: a render caught by a boundary, an uncaught error, an unhandled rejection. */
export type ClientErrorKind = 'render' | 'uncaught' | 'rejection';

/** The whole body of one report. */
export interface ClientErrorReport {
  kind: ClientErrorKind;
  /** The page's registry id; absent when the failure is outside a page. */
  page?: string;
  hosted: boolean;
}

/** Reports one failure of `kind`; the reporter adds the page and drops repeats. */
export type ReportClientError = (kind: ClientErrorKind) => void;

/** Sends one report body; the session request (`useApi`) or a host call. */
export type SendClientError = (path: string, init: RequestInit) => Promise<unknown> | undefined;

export interface ClientErrorReporterPorts {
  send: SendClientError;
  /** The current page id, or `null` outside a page. */
  page(): string | null;
  hosted: boolean;
  /** Milliseconds from any fixed origin (`performance.now`). */
  now(): number;
}

/** One report per kind and page in this window. */
export const CLIENT_ERROR_REPEAT_MS = 60_000;
/** The most reports one document sends. */
export const CLIENT_ERROR_MAX_REPORTS = 20;

/**
 * Posts each failure to {@link CLIENT_DIAGNOSTICS_PATH}, at most once per kind and page per
 * {@link CLIENT_ERROR_REPEAT_MS} and {@link CLIENT_ERROR_MAX_REPORTS} in all, so a failing loop
 * cannot flood the stream. A failed send is dropped: reports never retry or block the page.
 */
export function createClientErrorReporter(ports: ClientErrorReporterPorts): ReportClientError {
  const last = new Map<string, number>();
  let sent = 0;
  return (kind) => {
    if (sent >= CLIENT_ERROR_MAX_REPORTS) return;
    const page = ports.page();
    const key = `${kind}\u0000${page ?? ''}`;
    const at = ports.now();
    const previous = last.get(key);
    if (previous !== undefined && at - previous < CLIENT_ERROR_REPEAT_MS) return;
    last.set(key, at);
    sent += 1;
    const report: ClientErrorReport = { kind, hosted: ports.hosted };
    if (page !== null) report.page = page;
    try {
      void Promise.resolve(
        ports.send(CLIENT_DIAGNOSTICS_PATH, {
          method: 'POST',
          body: JSON.stringify(report),
          keepalive: true,
        }),
      ).catch(() => {
        /* dropped: a report never breaks the page */
      });
    } catch {
      /* dropped: a report never breaks the page */
    }
  };
}

/** The window events capture listens to; `window` in a browser. */
export interface ErrorEventTarget {
  addEventListener(type: 'error' | 'unhandledrejection', listener: (event: Event) => void): void;
  removeEventListener(type: 'error' | 'unhandledrejection', listener: (event: Event) => void): void;
}

/**
 * Reports every uncaught error and unhandled promise rejection of `target` to `report`, until
 * the returned function is called. Only the kind is passed on; the event is not read. A
 * resource that failed to load (an `error` event without an `ErrorEvent`) is not a page failure.
 */
export function installErrorCapture(
  report: ReportClientError,
  target: ErrorEventTarget = window,
): () => void {
  const onError = (event: Event) => {
    if (typeof ErrorEvent !== 'undefined' && !(event instanceof ErrorEvent)) return;
    report('uncaught');
  };
  const onRejection = () => report('rejection');
  target.addEventListener('error', onError);
  target.addEventListener('unhandledrejection', onRejection);
  return () => {
    target.removeEventListener('error', onError);
    target.removeEventListener('unhandledrejection', onRejection);
  };
}
