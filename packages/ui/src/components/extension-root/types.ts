import type { ReactNode } from 'react';

/**
 * How a standalone page uses the viewport's height. `viewport`: from 821 px wide (the
 * workbench's side-by-side breakpoint) the page is exactly the viewport's height, so a workbench,
 * `SplitPage`, or `BoardColumns` under the heading binds to it and each pane scrolls on its own;
 * narrower, the page grows and the document scrolls. `content`: the page always grows with its
 * content and the document scrolls.
 */
export type ExtensionPageHeight = 'viewport' | 'content';

export interface ExtensionRootProps {
  /** The feature id the daemon accepts for this page's client error reports. */
  page: string;
  /** Milliseconds from any fixed origin; the entry passes `performance.now`. */
  now: () => number;
  /** How the page uses the viewport's height; `viewport` by default. */
  height?: ExtensionPageHeight;
  /** The page component. */
  children: ReactNode;
}
