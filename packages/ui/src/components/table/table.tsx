// Table — generic typed data table. columns describe how to render each cell.
import type { ReactNode } from 'react';
import type { TableProps } from './types';

export function Table<T extends Record<string, unknown>>({ columns, rows, label }: TableProps<T>) {
  return (
    <div className="overflow-x-auto">
      <table aria-label={label} className="w-full border-collapse text-fs-4">
        <thead>
          <tr>
            {columns.map((c) => (
              <th
                key={c.key}
                scope="col"
                className="border-b border-border bg-panel-2 px-[18px] py-2.5 text-left text-[11.5px] font-semibold uppercase tracking-wide text-fg-muted"
              >
                {c.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row, i) => (
            <tr key={i} className="hover:bg-panel-2">
              {columns.map((c) => {
                const cell = c.render ? c.render(row) : (row[c.key] as ReactNode);
                return (
                  <td
                    key={c.key}
                    className={`border-b border-border px-[18px] py-2.5 align-top ${c.mono ? 'font-mono text-fs-3' : ''}`}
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
