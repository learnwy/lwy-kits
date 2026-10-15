// Chart — hand-drawn (no chart lib). LineChart (SVG area + polyline), BarChart (one column per
// bucket), and BarRow. Kept dependency-free because the shapes are trivial and lib-free is lighter.
import type { BarChartProps, BarRowProps, ChartBar, LineChartProps } from './types';

/**
 * Each bar's height in percent of the largest present value: a present value is at least 2 so
 * it stays visible; an absent value, or any value when every value is 0, is 0.
 */
export function barHeights(bars: readonly ChartBar[]): number[] {
  const peak = Math.max(0, ...bars.map((bar) => bar.value ?? 0));
  return bars.map((bar) =>
    bar.value === undefined || peak === 0 ? 0 : Math.max(2, (bar.value / peak) * 100),
  );
}

/** One column per bucket, first on the left; an absent value is a gap, and every bar is named. */
export function BarChart({ title, bars, summary, startLabel, endLabel }: BarChartProps) {
  const heights = barHeights(bars);
  return (
    <figure className="m-0 min-w-0">
      <figcaption className="mb-1.5 flex justify-between gap-2 text-fs-3 text-fg-muted">
        <span>{title}</span>
        {summary != null && <span className="tabular-nums">{summary}</span>}
      </figcaption>
      <div className="flex h-16 items-end gap-[2px] rounded-[var(--radius-sm)] bg-panel-2 px-1 pt-1">
        {bars.map((bar, i) => (
          <div
            key={bar.key}
            role="img"
            aria-label={bar.label}
            title={bar.label}
            className="flex h-full flex-1 items-end"
          >
            <div
              className="w-full rounded-t-[2px] bg-accent"
              style={{ height: `${heights[i]}%` }}
            />
          </div>
        ))}
      </div>
      {(startLabel != null || endLabel != null) && (
        <div className="mt-1 flex justify-between gap-2 text-fs-2 text-fg-dim tabular-nums">
          <span>{startLabel}</span>
          <span>{endLabel}</span>
        </div>
      )}
    </figure>
  );
}

export function LineChart({ series, width = 560, height = 160, pad = 8 }: LineChartProps) {
  const all = series.flatMap((s) => s.points);
  const max = Math.max(1, ...all);
  const min = Math.min(0, ...all);
  const span = max - min || 1;
  const n = Math.max(1, ...series.map((s) => s.points.length));
  const x = (i: number) => pad + (i * (width - 2 * pad)) / Math.max(1, n - 1);
  const y = (v: number) => height - pad - ((v - min) * (height - 2 * pad)) / span;

  return (
    <svg
      viewBox={`0 0 ${width} ${height}`}
      width="100%"
      preserveAspectRatio="none"
      className="block"
    >
      {[0, 1, 2].map((g) => {
        const gy = pad + (g * (height - 2 * pad)) / 2;
        return (
          <line
            key={g}
            x1={pad}
            x2={width - pad}
            y1={gy}
            y2={gy}
            stroke="var(--border)"
            strokeWidth={1}
          />
        );
      })}
      {series.map((s, si) => {
        if (!s.points.length) return null;
        // One bucket has no slope to draw: it spans the width as a level, not a point at the
        // left edge whose area fill would read as a wedge.
        const points = s.points.length === 1 ? [s.points[0], s.points[0]] : s.points;
        const at = (i: number) => (s.points.length === 1 ? (i === 0 ? pad : width - pad) : x(i));
        const pts = points.map((v, i) => `${at(i).toFixed(1)},${y(v).toFixed(1)}`).join(' ');
        const color = s.color || 'var(--accent)';
        return (
          <g key={si}>
            {si === 0 && (
              <polygon
                points={`${pad},${height - pad} ${pts} ${width - pad},${height - pad}`}
                fill={color}
                opacity={0.14}
              />
            )}
            <polyline
              points={pts}
              fill="none"
              stroke={color}
              strokeWidth={2}
              strokeLinejoin="round"
            />
          </g>
        );
      })}
    </svg>
  );
}

export function BarRow({ label, pct, value }: BarRowProps) {
  return (
    <div className="my-[7px] flex items-center gap-3">
      <div className="w-[120px] text-fs-4 text-fg-muted">{label}</div>
      <div className="h-2 flex-1 overflow-hidden rounded-md bg-panel-2">
        <div
          className="h-full rounded-md bg-accent"
          style={{ width: `${Math.max(0, Math.min(100, pct))}%` }}
        />
      </div>
      <div className="w-[52px] text-right text-fs-4 tabular-nums">{value}</div>
    </div>
  );
}
