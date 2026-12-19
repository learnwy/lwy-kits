/** Semantic series tone for {@link ColumnChart} bars. */
export type ColumnSeriesTone = 'series-1' | 'series-2' | 'series-3' | 'series-4' | 'accent';

/** One vertical bar/column entry in {@link ColumnChart}. */
export interface ColumnDatum {
  /** Stable datum identifier. */
  id: string;
  /** Short x-axis category label. */
  label: string;
  /** Non-negative primary bar magnitude. */
  value: number;
  /** Optional secondary comparison/stacked bar magnitude. */
  secondaryValue?: number;
  /** Token role coloring the primary bar (`series-1` by default). */
  tone?: ColumnSeriesTone;
}

/** Props for {@link ColumnChart}. */
export interface ColumnChartProps {
  /** Accessible summary label (`aria-label`). */
  label: string;
  /** Ordered column items. */
  data: readonly ColumnDatum[];
  /** Chart plot height in CSS pixels (`140` by default). */
  height?: number;
  /** Optional value formatter for tooltips and screen-reader labels. */
  formatValue?: (value: number) => string;
  /** Optional extra classes on the outer figure. */
  className?: string;
}

const TONE_VAR: Record<ColumnSeriesTone, string> = {
  'series-1': 'var(--series-1)',
  'series-2': 'var(--series-2)',
  'series-3': 'var(--series-3)',
  'series-4': 'var(--series-4)',
  accent: 'var(--accent)',
};

/**
 * Token-driven vertical column/bar chart (`var(--series-1..4)`) with accessible bar titles and
 * zero raw hex colors, complementing `LineChart` for daily/category volume comparisons.
 */
export function ColumnChart({
  label,
  data,
  height = 140,
  formatValue = (v) => String(v),
  className = '',
}: ColumnChartProps) {
  const max = Math.max(
    1,
    ...data.map((item) => Math.max(0, item.value) + Math.max(0, item.secondaryValue ?? 0)),
  );

  return (
    <figure
      role="img"
      aria-label={label}
      className={`m-0 flex flex-col gap-2${className ? ` ${className}` : ''}`}
    >
      <div
        className="flex items-end gap-1.5 border-b border-border px-1 pt-2"
        style={{ height: `${height}px` }}
      >
        {data.map((item) => {
          const primary = Math.max(0, item.value);
          const secondary = Math.max(0, item.secondaryValue ?? 0);
          const primaryPct = Math.min(100, (primary / max) * 100);
          const secondaryPct = Math.min(100 - primaryPct, (secondary / max) * 100);
          const summary =
            secondary > 0
              ? `${item.label}: ${formatValue(primary)} + ${formatValue(secondary)}`
              : `${item.label}: ${formatValue(primary)}`;
          return (
            <div
              key={item.id}
              title={summary}
              className="flex h-full min-w-0 flex-1 flex-col justify-end gap-0.5"
            >
              {secondary > 0 && (
                <span
                  aria-hidden="true"
                  className="w-full rounded-t-[var(--radius-xs)]"
                  style={{
                    height: `${Math.max(secondaryPct, 2)}%`,
                    backgroundColor: 'var(--series-2)',
                  }}
                />
              )}
              <span
                aria-hidden="true"
                className="w-full rounded-t-[var(--radius-xs)]"
                style={{
                  height: primary > 0 ? `${Math.max(primaryPct, 2)}%` : '2px',
                  backgroundColor:
                    primary > 0 ? TONE_VAR[item.tone ?? 'series-1'] : 'var(--border)',
                }}
              />
            </div>
          );
        })}
      </div>
      <div className="flex items-center gap-1.5 px-1">
        {data.map((item) => (
          <span key={item.id} className="min-w-0 flex-1 truncate text-center text-fg-dim text-fs-1">
            {item.label}
          </span>
        ))}
      </div>
    </figure>
  );
}
