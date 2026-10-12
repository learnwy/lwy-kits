// Chart — hand-drawn SVG (no chart lib). LineChart (area + polyline) + BarRow. Kept
// dependency-free because the shapes are trivial and lib-free is lighter.
import type { BarRowProps, LineChartProps } from './types';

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
