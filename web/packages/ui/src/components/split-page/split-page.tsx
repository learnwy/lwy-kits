import type { CSSProperties } from 'react';
import type { SplitPageProps } from './types';

/**
 * A two-pane page: from the `lg` breakpoint the two panes fill what the page container leaves
 * after the heading and scroll on their own, bound to that container's height (never to
 * viewport arithmetic, so a shell and an embedded host measure alike); below it the panes stack
 * and the page scrolls. The page's root is `flex h-full min-h-0 flex-col` with the heading
 * before this component; `PageFrame` provides that root, also inside a tab panel.
 */
export function SplitPage({ aside, children, asideWidth = '280px', asideLabel }: SplitPageProps) {
  return (
    <div
      className="grid gap-[18px] lg:min-h-0 lg:flex-1 lg:grid-cols-[var(--split-aside)_minmax(0,1fr)]"
      style={{ '--split-aside': asideWidth } as CSSProperties}
    >
      <aside
        aria-label={asideLabel}
        data-scroll-pane=""
        className="relative max-h-[40vh] min-h-0 overflow-y-auto overscroll-contain rounded-[var(--radius)] border border-border bg-panel p-1.5 shadow-[var(--shadow)] lg:max-h-none"
      >
        {aside}
      </aside>
      <div
        data-scroll-pane=""
        className="relative min-h-0 min-w-0 overscroll-contain lg:overflow-y-auto lg:pr-1"
      >
        {children}
      </div>
    </div>
  );
}
