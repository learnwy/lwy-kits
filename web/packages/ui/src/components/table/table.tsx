// Table — generic typed data table. columns describe how to render each cell; the options add
// a row-number column, a scroll box with a sticky header, and a compact density for wide data.
import type { ReactNode } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { tableMessages } from './table.strings';
import type { TableProps } from './types';

const HEAD =
  'border-b border-border bg-panel-2 text-left text-fs-2 font-medium tracking-wide text-fg-muted';

export function Table<T extends object>({
  columns,
  rows,
  label,
  rowNumbers = false,
  maxHeight,
  compact = false,
}: TableProps<T>) {
  const { t } = useI18n(tableMessages);
  const boxed = maxHeight !== undefined;
  const pad = compact
    ? 'max-w-[28ch] overflow-hidden text-ellipsis whitespace-nowrap px-2.5 py-1'
    : 'px-4 py-2.5';
  const stickyHead = boxed ? 'sticky top-0 z-[2]' : '';
  return (
    <div
      className={
        boxed
          ? 'relative max-w-full overflow-auto rounded-[var(--radius-sm)] border border-border bg-panel'
          : 'relative overflow-x-auto'
      }
      style={boxed ? { maxHeight } : undefined}
    >
      <table
        aria-label={label}
        className={`border-separate border-spacing-0 ${compact ? 'font-mono text-fs-3' : 'w-full text-fs-4'}`}
      >
        <thead>
          <tr>
            {rowNumbers && (
              <th
                scope="col"
                aria-label={t('table.rowNumber')}
                className={`${HEAD} ${pad} ${boxed ? 'sticky top-0 left-0 z-[3]' : ''}`}
              >
                #
              </th>
            )}
            {columns.map((c) => (
              <th key={c.key} scope="col" className={`${HEAD} ${pad} ${stickyHead}`}>
                {c.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="tabular-nums">
          {rows.map((row, i) => (
            <tr key={i} className="group hover:bg-panel-2">
              {rowNumbers && (
                <th
                  scope="row"
                  className={`border-b border-border bg-panel text-left font-normal text-fg-muted group-hover:bg-panel-2 ${pad} ${boxed ? 'sticky left-0 z-[1]' : ''}`}
                >
                  {i + 1}
                </th>
              )}
              {columns.map((c) => {
                const cell = c.render
                  ? c.render(row)
                  : ((row as Record<string, unknown>)[c.key] as ReactNode);
                const tone = c.cellTone?.(row) === 'warn' ? 'bg-[var(--warn-soft)]' : '';
                return (
                  <td
                    key={c.key}
                    title={c.cellTitle?.(row)}
                    className={`border-b border-border align-top ${pad} ${c.mono ? 'font-mono text-fs-3' : ''} ${tone}`}
                  >
                    {cell == null ? '' : cell}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
