// Comma-separated text (RFC 4180) for a download or a spreadsheet: fields quoted only when they
// must be, lines ended by CRLF unless the caller picks another line ending. Tab-separated text for
// the clipboard is `toTsv` (`tsv.ts`).

/**
 * One field as CSV text: in double quotes, with inner quotes doubled, when it holds `delimiter`
 * (default `,`), a quote, or a line break; as written otherwise.
 */
export function csvField(text: string, delimiter = ','): string {
  const quoted =
    text.includes(delimiter) || text.includes('"') || text.includes('\n') || text.includes('\r');
  return quoted ? `"${text.replace(/"/g, '""')}"` : text;
}

/** How `toCsv` joins fields and rows. */
export interface CsvWriteOptions {
  /** The field separator (default `,`). */
  delimiter?: string;
  /** What ends every row, the last included (default `\r\n`, as RFC 4180 writes it). */
  lineEnding?: string;
}

/**
 * Rows as CSV text, each field through `csvField` and each row ended by `lineEnding`. A row of
 * one empty field (or none) is written as `""`, so a reader keeps it as a record instead of
 * skipping a blank line.
 */
export function toCsv(rows: readonly (readonly string[])[], options: CsvWriteOptions = {}): string {
  const { delimiter = ',', lineEnding = '\r\n' } = options;
  let output = '';
  for (const row of rows) {
    const line =
      row.length <= 1 && (row[0] ?? '') === ''
        ? '""'
        : row.map((field) => csvField(field, delimiter)).join(delimiter);
    output += line + lineEnding;
  }
  return output;
}
