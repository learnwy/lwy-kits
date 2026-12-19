// GitHub-flavoured Markdown pipe tables (GFM §4.10) as text: escaping a value into a cell,
// reading a row's cells and a delimiter row's alignments, and rendering rows aligned to their
// widest cell in monospace columns (East Asian wide characters and emoji count as two).
import { displayWidth } from '#presentation/dates/text-measure';

/** A column's alignment, from its delimiter cell (`:--`, `:-:`, `--:`, `---`). */
export type ColumnAlign = 'left' | 'center' | 'right' | 'none';

/** What a line break inside a cell value becomes: `<br>` keeps it, `space` joins the lines. */
export type CellLineBreak = 'br' | 'space';

export interface CellOptions {
  /** Default `br`. */
  lineBreak?: CellLineBreak;
}

/**
 * `text` safe inside one table cell: backslashes and pipes escaped (a pipe would end the cell),
 * and each line break (CRLF, CR, or LF) as `<br>` or, with `lineBreak: 'space'`, the lines joined
 * by one space and the ends trimmed (a break would end the row).
 */
export function markdownCell(text: string, { lineBreak = 'br' }: CellOptions = {}): string {
  const escaped = text.replace(/[\\|]/g, '\\$&');
  return lineBreak === 'br'
    ? escaped.replace(/\r\n|\r|\n/g, '<br>')
    : escaped.replace(/\s*[\r\n]+\s*/g, ' ').trim();
}

/**
 * The cells of one table row: an optional leading and trailing pipe are dropped, the rest splits
 * at every pipe not escaped by a backslash, and each cell is trimmed. Escapes stay as written.
 * Pipes inside code spans split too, as the spec says; write `\|` to keep one in a cell.
 */
export function splitTableRow(line: string): string[] {
  let body = line.trim();
  if (body.startsWith('|')) body = body.slice(1);
  if (body.endsWith('|') && !body.endsWith('\\|')) body = body.slice(0, -1);
  const cells: string[] = [];
  let cell = '';
  for (let index = 0; index < body.length; index += 1) {
    const char = body[index];
    if (char === '\\' && body[index + 1] === '|') {
      cell += '\\|';
      index += 1;
    } else if (char === '|') {
      cells.push(cell.trim());
      cell = '';
    } else {
      cell += char;
    }
  }
  cells.push(cell.trim());
  return cells;
}

const DELIMITER_CELL = /^:?-+:?$/;

/** The alignments of a delimiter row, or `null` when the line is not one. */
export function delimiterAligns(line: string): ColumnAlign[] | null {
  if (!line.includes('-')) return null;
  const cells = splitTableRow(line);
  if (!cells.every((cell) => DELIMITER_CELL.test(cell))) return null;
  return cells.map((cell) => {
    const left = cell.startsWith(':');
    const right = cell.endsWith(':');
    if (left && right) return 'center';
    if (right) return 'right';
    return left ? 'left' : 'none';
  });
}

/** `text` padded with spaces to `width` columns on the side its alignment leaves open. */
function pad(text: string, width: number, align: ColumnAlign): string {
  const space = width - displayWidth(text);
  if (space <= 0) return text;
  if (align === 'right') return ' '.repeat(space) + text;
  if (align === 'center') {
    const before = Math.floor(space / 2);
    return ' '.repeat(before) + text + ' '.repeat(space - before);
  }
  return text + ' '.repeat(space);
}

function delimiter(width: number, align: ColumnAlign): string {
  if (align === 'center') return `:${'-'.repeat(width - 2)}:`;
  if (align === 'left') return `:${'-'.repeat(width - 1)}`;
  if (align === 'right') return `${'-'.repeat(width - 1)}:`;
  return '-'.repeat(width);
}

export interface TableRenderOptions {
  /** Written before every line, such as a list item's indentation. Default none. */
  indent?: string;
}

/**
 * A table's lines (header, delimiter, body), every column padded to its widest cell (at least
 * three, the shortest delimiter) on the side its alignment leaves open. `aligns` decides the
 * column count: a short row gets empty cells, and cells beyond it (which GFM ignores) are kept
 * after the aligned ones so nothing is lost. Cells are Markdown already; escape values with
 * `markdownCell` first.
 */
export function renderMarkdownTable(
  rows: readonly (readonly string[])[],
  aligns: readonly ColumnAlign[],
  { indent = '' }: TableRenderOptions = {},
): string[] {
  const columns = aligns.length;
  const widths = aligns.map((_, column) =>
    Math.max(3, ...rows.map((row) => displayWidth(row[column] ?? ''))),
  );
  const render = (cells: readonly string[]) => {
    const aligned = widths.map((width, column) => pad(cells[column] ?? '', width, aligns[column]));
    return `${indent}| ${[...aligned, ...cells.slice(columns)].join(' | ')} |`;
  };
  const [header = [], ...body] = rows;
  return [
    render(header),
    `${indent}| ${widths.map((width, column) => delimiter(width, aligns[column])).join(' | ')} |`,
    ...body.map(render),
  ];
}
