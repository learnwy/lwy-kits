// Markdown — the ONLY place `marked` + `dompurify` are imported (wrapping rule). Parses md to
// HTML then sanitizes before injecting. Use for any rendered markdown (skill files, docs).
import { marked } from 'marked';
import DOMPurify from 'dompurify';
import { useMemo } from 'react';
import type { MarkdownProps } from './types';

export function Markdown({ source, className }: MarkdownProps) {
  const html = useMemo(() => {
    const raw = marked.parse(source ?? '', { async: false }) as string;
    return DOMPurify.sanitize(raw);
  }, [source]);
  return <div className={`lwy-md ${className ?? ''}`} dangerouslySetInnerHTML={{ __html: html }} />;
}
