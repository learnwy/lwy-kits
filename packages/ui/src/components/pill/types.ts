import type { ReactNode } from 'react';

export type PillTone = 'ok' | 'warn' | 'crit' | 'info' | 'muted';

export interface PillProps {
  tone?: PillTone;
  children: ReactNode;
}
