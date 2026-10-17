// Fixture for `make check`: the no-raw-colour, no-raw-font-size, and no-raw-relative-time
// plugins accept this view. Its colours and sizes are token classes, a `#` that is no colour
// (an anchor, an issue number) and the word "dark" in prose stay allowed, and times go through
// the kit's formatter.
import type { ReactNode } from 'react';

declare function formatRelative(then: number, now: number, locale: string): string;

export function Summary({ now, locale }: { now: number; locale: string }): ReactNode {
  return (
    <section className="bg-panel text-fg-muted border-border text-fs-1 md:text-fs-2">
      <a href="#details" className="text-accent hover:bg-panel-2">
        Issue #12
      </a>
      <p title="Switch to dark: the theme follows the system">{formatRelative(0, now, locale)}</p>
      <span style={{ fontSize: 'var(--font-size-1)', color: 'var(--fg)' }}>ok</span>
      <h2 className="text-fs-heading md:text-fs-title">Heading</h2>
      <p className="text-fs-display-sm lg:text-fs-display">Display</p>
      <span style={{ fontSize: 'var(--font-size-display)' }}>big</span>
    </section>
  );
}
