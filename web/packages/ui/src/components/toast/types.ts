import type { ReactNode } from 'react';
import type { NoticeTone } from '#ui/components/notice';

export interface ToastOptions {
  /** `info` by default. */
  tone?: NoticeTone;
  title: ReactNode;
  description?: ReactNode;
  /**
   * Milliseconds before it dismisses itself, or `null` to stay until dismissed. By default a
   * success or information toast leaves after `NOTICE_TIMEOUT_MS`; a warning or error stays.
   */
  duration?: number | null;
}

/** An opaque handle for one shown toast. */
export type ToastId = number;

export interface ToastApi {
  /** Shows a toast and returns its handle. */
  show: (toast: ToastOptions) => ToastId;
  /** Removes a toast; an unknown or already removed handle is ignored. */
  dismiss: (id: ToastId) => void;
}

export interface ToastProviderProps {
  children: ReactNode;
}
