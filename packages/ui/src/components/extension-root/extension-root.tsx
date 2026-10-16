import { useEffect, useRef, useState } from 'react';
import { ErrorBoundary } from '../../errors/error-boundary';
import { createClientErrorReporter, installErrorCapture } from '../../errors/error-capture';
import { HOST_TOKEN, useApi, useApiSession } from '../../hooks/use-api';
import { usePreferenceAppearance } from '../../hooks/use-preferences';
import type { ExtensionRootProps } from './types';

/**
 * What a static extension page's entry mounts its page component in: the host concerns the
 * console's shell provides when it renders a page natively. It applies the reader's appearance
 * preferences, catches a render failure below it (the kit's notice with a retry), and reports
 * that, every uncaught error, and every unhandled rejection by kind only to the daemon's
 * `POST /api/diagnostics/client` under `page`. Nothing the reader typed or saw is in a report;
 * opened from a file or offline, the report fails and is dropped.
 */
export function ExtensionRoot({ page, now, children }: ExtensionRootProps) {
  usePreferenceAppearance();
  const request = useApi('base');
  const hosted = useApiSession().token === HOST_TOKEN;
  const send = useRef(request);
  send.current = request;
  const [report] = useState(() =>
    createClientErrorReporter({
      send: (path, init) => send.current(path, init),
      page: () => page,
      hosted,
      now,
    }),
  );
  useEffect(() => installErrorCapture(report), [report]);
  return <ErrorBoundary onError={() => report('render')}>{children}</ErrorBoundary>;
}
