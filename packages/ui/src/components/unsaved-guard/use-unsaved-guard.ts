// useUnsavedGuard — an editor with unsaved changes asks before they are thrown away: the browser's
// own leave-page prompt (`beforeunload`) while `dirty`, and `confirmDiscard()`, the kit's dialog
// question, for the page's own ways out (closing a drawer, switching to another item).
import { useCallback, useEffect, useRef } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { useConfirm } from '#ui/components/dialog';
import type { UnsavedGuard, UnsavedGuardOptions } from './types';
import { unsavedGuardMessages } from './unsaved-guard.strings';

export function useUnsavedGuard(dirty: boolean, options: UnsavedGuardOptions = {}): UnsavedGuard {
  const { t } = useI18n(unsavedGuardMessages);
  const { confirm, dialog } = useConfirm();
  // The latest values, so `confirmDiscard` keeps one identity across renders.
  const latest = useRef({ dirty, message: options.message });
  latest.current = { dirty, message: options.message };

  useEffect(() => {
    if (!dirty) return;
    const leave = (event: BeforeUnloadEvent) => {
      event.preventDefault();
      // Older engines show the prompt only when returnValue is set.
      event.returnValue = '';
    };
    window.addEventListener('beforeunload', leave);
    return () => window.removeEventListener('beforeunload', leave);
  }, [dirty]);

  const confirmDiscard = useCallback(async () => {
    if (!latest.current.dirty) return true;
    return confirm({
      title: t('Discard unsaved changes?'),
      message: latest.current.message ?? t('Your changes have not been saved and will be lost.'),
      confirmLabel: t('Discard'),
      cancelLabel: t('Keep editing'),
      tone: 'danger',
    });
  }, [confirm, t]);

  return { confirmDiscard, dialog };
}
