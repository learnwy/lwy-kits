// What the date and time readers share about typed text: the full-width forms an input method
// gives, and where the caret goes when the text is regrouped under it.

/**
 * Full-width forms an input method gives (digits U+FF10–FF19, U+FF0D U+FF0E U+FF0F U+FF1A, the
 * ideographic space and full stop), as their ASCII counterparts. One character for one, so
 * offsets hold.
 */
export function normalizeWidth(text: string): string {
  let out = '';
  for (const char of text) {
    const point = char.codePointAt(0) ?? 0;
    if (point >= 0xff10 && point <= 0xff19) out += String(point - 0xff10);
    else if (point === 0xff0d) out += '-';
    else if (point === 0xff0e || point === 0x3002) out += '.';
    else if (point === 0xff0f) out += '/';
    else if (point === 0xff1a) out += ':';
    else if (point === 0x3000) out += ' ';
    else out += char;
  }
  return out;
}

/**
 * Where the caret goes in `out` so it stays after the same digit it followed in `typed`; past an
 * inserted `separator` when the reader had just typed one.
 */
export function caretAfterSameDigit(
  typed: string,
  caret: number,
  out: string,
  separator: string,
): number {
  const digitsBefore = typed.slice(0, caret).split(separator).join('').length;
  let position = 0;
  for (let seen = 0; position < out.length && seen < digitsBefore; position += 1) {
    if (out[position] !== separator) seen += 1;
  }
  if (typed[caret - 1] === separator && out[position] === separator) position += 1;
  return position;
}
