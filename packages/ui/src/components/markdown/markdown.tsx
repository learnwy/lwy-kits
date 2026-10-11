// Markdown — renders markdown through @lwy/presentation/markdown (the kit's one marked +
// DOMPurify pipeline) and wraps tables for horizontal scrolling. Use for any rendered markdown
// (skill files, docs, reports).
import { renderMarkdown } from '@lwy/presentation/markdown';
import { useMemo } from 'react';
import type { MarkdownProps } from './types';

export function Markdown({ source, className }: MarkdownProps) {
  const html = useMemo(
    () =>
      renderMarkdown(source ?? '')
        .replace(/<table\b/g, '<div class="lwy-md-table-wrap"><table')
        .replace(/<\/table>/g, '</table></div>'),
    [source],
  );
  return <div className={`lwy-md ${className ?? ''}`} dangerouslySetInnerHTML={{ __html: html }} />;
}
