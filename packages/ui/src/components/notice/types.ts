import type { ReactNode } from 'react';
import type { PillTone } from '#ui/components/pill';

/**
 * The status vocabulary shared with `Pill` and the design tokens: `info`, `ok` (success),
 * `warn` (warning), and `crit` (error).
 */
export type NoticeTone = Exclude<PillTone, 'muted'>;

export interface NoticeProps {
  tone: NoticeTone;
  /** The one-line summary, shown first in bold. */
  title?: ReactNode;
  /** Further lines or detail. */
  children?: ReactNode;
  /** Shows a dismiss button that calls this. */
  onDismiss?: () => void;
}
