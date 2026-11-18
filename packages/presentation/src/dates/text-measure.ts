// How long a text is in each unit people and programs count: code points, UTF-16 code units (what
// JavaScript's `length` and an editor's offset count), UTF-8 bytes (what a wire or a file holds),
// user-perceived characters (grapheme clusters), and monospace columns; and the line and column a
// UTF-16 offset falls on.

interface Segmenter {
  segment(text: string): Iterable<{ segment: string }>;
}

// `Intl.Segmenter` is ES2022; the shared tsconfig's lib is ES2020, though every engine the kit
// supports (and Node 22) has it, so the constructor is typed here rather than widening the lib.
const Segmenter = (
  Intl as unknown as {
    Segmenter: new (locale: string, options: { granularity: 'grapheme' }) => Segmenter;
  }
).Segmenter;

const graphemeSegmenter = new Segmenter('en', { granularity: 'grapheme' });

/** The user-perceived characters of `text` (`e` + combining acute is one; a flag is one). */
export function graphemes(text: string): string[] {
  return Array.from(graphemeSegmenter.segment(text), ({ segment }) => segment);
}

/** The UTF-8 bytes `text` encodes to; a lone surrogate counts as U+FFFD (3 bytes), as encoders write it. */
export function utf8Length(text: string): number {
  let bytes = 0;
  for (const char of text) {
    const codePoint = char.codePointAt(0) ?? 0;
    bytes += codePoint < 0x80 ? 1 : codePoint < 0x800 ? 2 : codePoint < 0x10000 ? 3 : 4;
  }
  return bytes;
}

/** A text's size in each unit. */
export interface TextSizes {
  codePoints: number;
  graphemes: number;
  utf16: number;
  utf8: number;
}

/** The size of `text` in code points, graphemes, UTF-16 code units, and UTF-8 bytes. */
export function textSizes(text: string): TextSizes {
  return {
    codePoints: Array.from(text).length,
    graphemes: graphemes(text).length,
    utf16: text.length,
    utf8: utf8Length(text),
  };
}

// Monospace display width (UAX #11, simplified): East Asian Wide and Fullwidth characters and
// emoji take two columns, combining marks and joiners none, everything else one.
const WIDE: readonly [number, number][] = [
  [0x1100, 0x115f],
  [0x2e80, 0x303e],
  [0x3041, 0x33ff],
  [0x3400, 0x4dbf],
  [0x4e00, 0x9fff],
  [0xa000, 0xa4cf],
  [0xac00, 0xd7a3],
  [0xf900, 0xfaff],
  [0xfe30, 0xfe4f],
  [0xff00, 0xff60],
  [0xffe0, 0xffe6],
  [0x1f300, 0x1f64f],
  [0x1f900, 0x1f9ff],
  [0x20000, 0x3fffd],
];

/** Combining marks (variation selectors among them), zero-width spaces and joiners, the BOM. */
const ZERO = /^(?:\p{M}|[\u{200b}-\u{200f}\u{2060}\u{feff}])$/u;

function codePointWidth(char: string): number {
  if (ZERO.test(char)) return 0;
  const codePoint = char.codePointAt(0) ?? 0;
  return WIDE.some(([from, to]) => codePoint >= from && codePoint <= to) ? 2 : 1;
}

/**
 * The columns `text` takes in a monospace font (a table aligned in an editor, a terminal): each
 * grapheme as wide as its widest code point, so two CJK ideographs are 4, `e` + combining acute 1, and an emoji
 * with a skin-tone modifier 2.
 */
export function displayWidth(text: string): number {
  let width = 0;
  for (const segment of graphemes(text)) {
    let widest = 0;
    for (const char of segment) widest = Math.max(widest, codePointWidth(char));
    width += widest;
  }
  return width;
}

/** A 1-based line and column; the column counts code points. */
export interface TextPosition {
  line: number;
  column: number;
}

/**
 * The line and column a UTF-16 offset falls on, as a person counts them: 1-based, CRLF, CR, and
 * LF each end a line, and a column is one code point (an emoji is one column, not two). An
 * offset between CR and LF starts the next line; one past the end clamps to the end.
 */
export function textPosition(text: string, offset: number): TextPosition {
  let line = 1;
  let column = 1;
  const end = Math.min(offset, text.length);
  for (let at = 0; at < end; ) {
    const char = text[at];
    if (char === '\r' && text[at + 1] === '\n' && at + 1 < end) {
      line += 1;
      column = 1;
      at += 2;
    } else if (char === '\n' || char === '\r') {
      line += 1;
      column = 1;
      at += 1;
    } else {
      column += 1;
      at += (text.codePointAt(at) ?? 0) > 0xffff ? 2 : 1;
    }
  }
  return { line, column };
}
