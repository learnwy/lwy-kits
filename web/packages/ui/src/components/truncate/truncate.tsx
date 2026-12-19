// Truncate — one line of text cut with an ellipsis by CSS, never by slicing the string: the DOM
// keeps the full text, so assistive technology reads all of it exactly once, and the title shows
// it on hover.
import type { TruncateProps } from './types';

export function Truncate({ text, mono = false, className }: TruncateProps) {
  return (
    <span
      title={text}
      className={`block min-w-0 truncate ${mono ? 'font-mono' : ''} ${className ?? ''}`}
    >
      {text}
    </span>
  );
}
