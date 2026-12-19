import { useEffect, useRef, useState } from 'react';
import { HostStoreProvider } from '#ui/components/host-store-provider';
import { ErrorBoundary } from '#ui/errors/error-boundary';
import { createClientErrorReporter, installErrorCapture } from '#ui/errors/error-capture';
import { HOST_TOKEN, useApi, useApiSession } from '#ui/hooks/use-api';
import { usePreferenceAppearance } from '#ui/hooks/use-preferences';
import type { ExtensionRootProps } from './types';

/**
 * What a static extension page's entry mounts its page component in: the host concerns the
 * web app's shell provides when it renders a page natively. It applies the reader's appearance
 * preferences, keeps the page's stored values in its host's store when framed
 * (`HostStoreProvider`), catches a render failure below it (the kit's notice with a retry), and reports
 * that, every uncaught error, and every unhandled rejection by kind only to the daemon's
 * `POST /api/diagnostics/client` under `page`. Nothing the reader typed or saw is in a report;
 * opened from a file or offline, the report fails and is dropped.
 *
 * It also lays the page out: centred with the page gutters, one flex column, and (by default)
 * the viewport's height from 821 px, with its mount point given the full-height chain
 * (`extension-root.css`), so a page component renders its frame directly and adds no wrapper or
 * stylesheet of its own for this.
 */
export function ExtensionRoot({ page, now, height = 'viewport', children }: ExtensionRootProps) {
  usePreferenceAppearance();
  const request = useApi('base');
  const hosted = useApiSession().token === HOST_TOKEN;
  const send = useRef(request);
  send.current = request;
  const [report] = useState(() =>
    createClientErrorReporter({
      send: (path, init) => send.current(path, { ...init, ignoreConnectionStatus: true }),
      page: () => page,
      hosted,
      now,
    }),
  );
  useEffect(() => installErrorCapture(report), [report]);
  return (
    <div className="lwy-extension-page" data-height={height}>
      <HostStoreProvider>
        <ErrorBoundary onError={() => report('render')}>{children}</ErrorBoundary>
      </HostStoreProvider>
    </div>
  );
}
