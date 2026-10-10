// Pill — status chip. tone maps to semantic tokens.
import type { PillProps, PillTone } from './types';

const TONE: Record<PillTone, string> = {
  ok: 'text-[var(--ok)] bg-[var(--ok-soft)]',
  warn: 'text-[var(--warn)] bg-[var(--warn-soft)]',
  crit: 'text-[var(--crit)] bg-[var(--crit-soft)]',
  info: 'text-[var(--info)] bg-[var(--info-soft)]',
  muted: 'text-fg-dim bg-panel-2 border border-border',
};

export function Pill({ tone = 'muted', children }: PillProps) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-[11.5px] font-medium ${TONE[tone]}`}
    >
      {children}
    </span>
  );
}
