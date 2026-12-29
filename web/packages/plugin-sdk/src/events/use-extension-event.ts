import {
  endpointPath,
  type ExtensionEvent,
  sendJson,
  type StreamTicket,
  withQuery,
} from '@learnwy/host';
import { useApi } from '@learnwy/ui';
import { useEffect, useRef } from 'react';

/**
 * Subscribe to real-time server-sent events (`/api/ext/<id>/events`) for an extension.
 * Automatically mints one-use stream tickets via the plugin's scoped API session and reconnects
 * with bounded backoff when the SSE stream closes.
 */
export function useExtensionEvent(
  extensionId: string,
  eventType: string,
  onEvent: (event: ExtensionEvent) => void,
  enabled = true,
): void {
  const request = useApi();
  const callbackRef = useRef(onEvent);
  callbackRef.current = onEvent;

  useEffect(() => {
    if (!enabled || !extensionId || typeof EventSource === 'undefined') return;
    let cancelled = false;
    let source: EventSource | null = null;
    let retryTimer: ReturnType<typeof setTimeout> | null = null;
    let attempt = 0;

    const connect = async () => {
      if (cancelled) return;
      try {
        const { ticket } = await sendJson<StreamTicket>(
          request,
          'POST',
          endpointPath('/api/ext/:extensionId/events/ticket', { extensionId }),
          undefined,
          { ignoreConnectionStatus: true },
        );
        if (!ticket || cancelled) return;
        const url = withQuery(endpointPath('/api/ext/:extensionId/events', { extensionId }), {
          ticket,
        });
        const es = new EventSource(url);
        source = es;
        attempt = 0;
        const handleMessage = (raw: MessageEvent<string>) => {
          try {
            const parsed = JSON.parse(raw.data) as ExtensionEvent;
            callbackRef.current(parsed);
          } catch {
            /* ignore malformed frame */
          }
        };
        es.addEventListener(eventType, handleMessage as EventListener);
        es.onerror = () => {
          es.close();
          if (cancelled) return;
          const delayMs = Math.min(15_000, 1000 * 2 ** Math.min(attempt, 4));
          attempt += 1;
          retryTimer = setTimeout(() => void connect(), delayMs);
        };
      } catch {
        if (cancelled) return;
        const delayMs = Math.min(15_000, 1000 * 2 ** Math.min(attempt, 4));
        attempt += 1;
        retryTimer = setTimeout(() => void connect(), delayMs);
      }
    };

    void connect();
    return () => {
      cancelled = true;
      if (retryTimer !== null) clearTimeout(retryTimer);
      source?.close();
    };
  }, [enabled, eventType, extensionId, request]);
}
