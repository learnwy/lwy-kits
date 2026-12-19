// Tab-separated text: the form a spreadsheet pastes into columns. A page builds it from the
// strings it shows and hands it to the kit's `CopyButton`.

/**
 * Rows as tab-separated text with a header line. A tab or line break inside a cell becomes a
 * space, so it cannot split the cell or the row.
 */
export function toTsv(header: readonly string[], rows: readonly (readonly string[])[]): string {
  const line = (cells: readonly string[]) =>
    cells.map((cell) => cell.replace(/[\t\r\n]+/g, ' ')).join('\t');
  return [line(header), ...rows.map(line)].join('\n');
}
