import type { ReactNode } from 'react';

export interface UnsavedGuardOptions {
  /** The detail under the question; the kit's default sentence when absent. */
  message?: ReactNode;
}

export interface UnsavedGuard {
  /**
   * Resolves `true` at once when nothing is unsaved, else asks "Discard unsaved changes?" and
   * resolves the answer. Pass it as a Drawer's `confirmClose`, and await it before the page
   * switches the editor to another subject.
   */
  confirmDiscard: () => Promise<boolean>;
  /** The question's dialog; render it once while the guard is mounted. */
  dialog: ReactNode;
}
