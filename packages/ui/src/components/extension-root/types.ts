import type { ReactNode } from 'react';

export interface ExtensionRootProps {
  /** The feature id the daemon accepts for this page's client error reports. */
  page: string;
  /** Milliseconds from any fixed origin; the entry passes `performance.now`. */
  now: () => number;
  /** The page component. */
  children: ReactNode;
}
