import type { ReactNode } from 'react';

export interface SplitPageProps {
  /** The narrow pane: a list or tree the reader picks from. */
  aside: ReactNode;
  /** The wide pane: what was picked. */
  children: ReactNode;
  /** Width of the aside column from the `lg` breakpoint up. */
  asideWidth?: string;
  /** Accessible name of the aside pane. */
  asideLabel?: string;
}
