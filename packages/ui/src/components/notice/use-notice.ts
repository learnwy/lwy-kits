import { useEffect, useState } from 'react';
import { noticeTimeout } from './notice.helpers';
import type { NoticeTone } from './types';

/**
 * A page's last outcome as state. A success or information message dismisses itself after
 * `NOTICE_TIMEOUT_MS`; a warning or an error stays until it is dismissed or replaced. The
 * message shape is the caller's, as long as it carries a `tone`.
 */
export function useNotice<N extends { tone: NoticeTone }>() {
  const [notice, setNotice] = useState<N | null>(null);
  useEffect(() => {
    if (!notice) return;
    const timeout = noticeTimeout(notice.tone);
    if (timeout === null) return;
    const timer = window.setTimeout(() => setNotice(null), timeout);
    return () => window.clearTimeout(timer);
  }, [notice]);
  return [notice, setNotice] as const;
}
