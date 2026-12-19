import type { NoticeTone } from './types';

/** How long a success or information message stays before it dismisses itself. */
export const NOTICE_TIMEOUT_MS = 5000;

/**
 * Milliseconds until a message of `tone` dismisses itself, or `null` when it stays until it is
 * dismissed or replaced: a warning or an error waits to be read.
 */
export function noticeTimeout(tone: NoticeTone): number | null {
  return tone === 'ok' || tone === 'info' ? NOTICE_TIMEOUT_MS : null;
}

/** An error interrupts (`alert`); every other tone is announced politely (`status`). */
export function noticeRole(tone: NoticeTone): 'alert' | 'status' {
  return tone === 'crit' ? 'alert' : 'status';
}

/** The border and background of a message of `tone`, from the semantic tokens. */
export const noticeToneClass: Readonly<Record<NoticeTone, string>> = {
  info: 'border-[var(--info)] bg-[var(--info-soft)]',
  ok: 'border-[var(--ok)] bg-[var(--ok-soft)]',
  warn: 'border-[var(--warn)] bg-[var(--warn-soft)]',
  crit: 'border-[var(--crit)] bg-[var(--crit-soft)]',
};
