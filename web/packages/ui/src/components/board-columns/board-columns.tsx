import { type CSSProperties, useId } from 'react';
import type { BoardColumnsProps } from './types';

/**
 * Board columns (a kanban, a worklog board): one column per group, each with a fixed header and
 * its own items.
 *
 * From the `lg` breakpoint the board takes the height its page leaves under the heading and the
 * document does not scroll: each column's body scrolls on its own, and when the columns do not
 * fit side by side at `minColumnWidth` the board scrolls sideways. That needs a definite height:
 * the board is a flex item (`flex: 1; min-height: 0`), so every ancestor up to the page's
 * scroll container must be one flex column. `PageFrame` is one, so a page opts in by rendering
 * the board directly in the frame (or in a tab); a wrapper between them needs
 * `flex min-h-0 flex-1 flex-col`, and the page's own root a height (`h-full`). Below `lg` the
 * columns wrap into a grid and the page scrolls normally.
 *
 * Each column body is a focusable region named by the column's title, so a keyboard reaches and
 * scrolls it.
 */
export function BoardColumns({
  columns,
  label,
  minColumnWidth = 240,
  gap = 12,
}: BoardColumnsProps) {
  const id = useId();
  const style = {
    '--board-min': `${minColumnWidth}px`,
    '--board-gap': `${gap}px`,
  } as CSSProperties;
  return (
    <section
      aria-label={label}
      style={style}
      className="lwy-board-columns relative grid gap-[var(--board-gap)] [grid-template-columns:repeat(auto-fill,minmax(min(100%,var(--board-min)),1fr))] lg:min-h-0 lg:flex-1 lg:grid-flow-col lg:grid-rows-[minmax(0,1fr)] lg:overflow-x-auto lg:overscroll-x-contain lg:[grid-auto-columns:minmax(var(--board-min),1fr)] lg:[grid-template-columns:none]"
    >
      {columns.map((column) => {
        const titleId = `${id}-${column.id}`;
        return (
          <div
            key={column.id}
            data-board-column={column.id}
            className="flex min-w-0 flex-col rounded-[var(--radius)] border border-border bg-panel-2 lg:min-h-0"
          >
            <header className="flex-none px-3.5 pt-3 pb-2">
              <h2 className="m-0 flex items-baseline gap-2 text-fs-4 font-semibold text-fg-muted">
                <span id={titleId}>{column.title}</span>
                {column.count != null && (
                  <span className="font-normal tabular-nums text-fg-dim">{column.count}</span>
                )}
              </h2>
              {column.description != null && (
                <p className="m-0 mt-0.5 text-fs-3 text-fg-dim">{column.description}</p>
              )}
            </header>
            <section
              aria-labelledby={titleId}
              // biome-ignore lint/a11y/noNoninteractiveTabindex: a scroll region a keyboard must reach
              tabIndex={0}
              data-board-pane=""
              className="relative min-h-0 flex-1 px-2.5 pb-2.5 outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent)] lg:overflow-y-auto lg:overscroll-contain"
            >
              {column.children}
            </section>
          </div>
        );
      })}
    </section>
  );
}
