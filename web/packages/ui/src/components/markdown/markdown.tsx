// Markdown — renders markdown through @learnwy/presentation/markdown (the kit's one marked +
// DOMPurify pipeline) and wraps tables for horizontal scrolling. Use for any rendered markdown
// (skill files, docs, reports); `headingIds` makes in-document anchors work.
import { renderMarkdown } from '@learnwy/presentation/markdown';
import { useMemo } from 'react';
import type { MarkdownProps } from './types';

/** Moves every heading tag down `offset` levels, capped at `h6`. */
function shiftHeadings(html: string, offset: number): string {
  if (offset <= 0) return html;
  return html.replace(
    /<(\/?)h([1-6])\b/g,
    (_, close: string, level: string) => `<${close}h${Math.min(6, Number(level) + offset)}`,
  );
}

export function Markdown({
  source,
  className,
  headingIds = false,
  headingOffset = 0,
}: MarkdownProps) {
  const html = useMemo(
    () =>
      shiftHeadings(renderMarkdown(source ?? '', {}, { headingIds }), headingOffset)
        .replace(/<table\b/g, '<div class="lwy-md-table-wrap"><table')
        .replace(/<\/table>/g, '</table></div>'),
    [source, headingIds, headingOffset],
  );
  return <div className={`lwy-md ${className ?? ''}`} dangerouslySetInnerHTML={{ __html: html }} />;
}
