// LineChart — hand-drawn SVG lines (no chart library). A sparkline stretched to its container,
// or, with an axis or a marker, a chart drawn to scale in real pixels with ticks, captions, a
// linear or logarithmic value axis, markers, shaded value bands (`line-chart.bands.tsx`), and a
// legend that repeats each line's dash pattern.
import { useId } from 'react';
import { useElementWidth } from '#ui/hooks/use-element-width';
import { formatNumber, useLocale } from '#ui/hooks/use-i18n';
import { TICK_GAP_PX, valueAxisMargin } from './chart.margin';
import { resolveAxis } from './chart.scale';
import { BandRects, BandSwatch, bandValues, useBandDescription } from './line-chart.bands';
import type { ChartBand, LineChartProps, Series, SeriesSwatchProps } from './types';

const ACCENT = 'var(--accent)';

/** A short sample of a series' line: its colour and dash pattern. */
export function SeriesSwatch({ color = ACCENT, dash }: SeriesSwatchProps) {
  return (
    <svg width="24" height="10" aria-hidden="true" className="flex-none">
      <line
        x1="1"
        x2="23"
        y1="5"
        y2="5"
        stroke={color}
        strokeWidth="2.5"
        strokeDasharray={dash}
        strokeLinecap="round"
      />
    </svg>
  );
}

const LEGEND_ITEM = 'flex items-center gap-1.5 text-fs-3 text-fg-muted';

function Legend({ series, bands }: { series: readonly Series[]; bands: readonly ChartBand[] }) {
  const named = series.filter((s) => s.label);
  if (named.length === 0 && bands.length === 0) return null;
  return (
    <ul data-part="chart-legend" className="m-0 mt-2 flex list-none flex-wrap gap-x-4 gap-y-1 p-0">
      {named.map((s, i) => (
        <li key={s.id ?? i} data-series={s.id} className={LEGEND_ITEM}>
          <SeriesSwatch color={s.color} dash={s.dash} />
          {s.label}
        </li>
      ))}
      {bands.map((band, i) => (
        <li key={`band-${band.id ?? i}`} data-band={band.id} className={LEGEND_ITEM}>
          <BandSwatch tone={band.tone} />
          {band.label}
        </li>
      ))}
    </ul>
  );
}

const xsOf = (s: Series) => s.x ?? s.points.map((_, i) => i);

export function LineChart(props: LineChartProps) {
  const bands = props.bands ?? [];
  const scaled =
    props.xAxis !== undefined || props.yAxis !== undefined || props.markers || bands.length > 0;
  return (
    <div className="min-w-0" data-part="line-chart">
      {scaled ? <ScaledLines {...props} /> : <Sparkline {...props} />}
      {props.legend && <Legend series={props.series} bands={bands} />}
    </div>
  );
}

/** The stretched sparkline: index on x, three guide lines, the first series' area filled. */
function Sparkline({
  series,
  width = 560,
  height = 160,
  pad = 8,
  area = true,
  label,
}: LineChartProps) {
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
      role={label ? 'img' : undefined}
      aria-label={label}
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
        const color = s.color || ACCENT;
        return (
          <g key={s.id ?? si} data-series={s.id}>
            {si === 0 && area && (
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
              strokeDasharray={s.dash}
              strokeWidth={2}
              strokeLinejoin="round"
            />
          </g>
        );
      })}
    </svg>
  );
}

const TICK_TEXT = 'text-fs-2 tabular-nums';

/** The chart drawn to scale: real pixels at its container's width, axes, markers, clipping. */
function ScaledLines({
  series,
  height = 240,
  xAxis,
  yAxis,
  markers = [],
  bands = [],
  area = true,
  label,
}: LineChartProps) {
  const locale = useLocale();
  const clip = useId();
  const described = useId();
  const [ref, width] = useElementWidth(560);
  const xs = resolveAxis(xAxis, series.flatMap(xsOf));
  const ys = resolveAxis(yAxis, [...series.flatMap((s) => s.points), ...bandValues(bands)]);
  const xText = xAxis?.format ?? ((value: number) => formatNumber(locale, value));
  const yText = yAxis?.format ?? ((value: number) => formatNumber(locale, value));
  // The value axis takes as much room as its widest tick label, so a currency label fits.
  const margin = {
    left: yAxis ? valueAxisMargin(ys.ticks.map(yText), width) : 12,
    right: 14,
    top: yAxis?.label ? 24 : 10,
    bottom: xAxis ? (xAxis.label ? 40 : 24) : 10,
  };
  const plot = {
    left: margin.left,
    top: margin.top,
    width: Math.max(40, width - margin.left - margin.right),
    height: Math.max(40, height - margin.top - margin.bottom),
  };
  const bottom = plot.top + plot.height;
  const px = (value: number) => plot.left + xs.share(value) * plot.width;
  const py = (value: number) => plot.top + (1 - ys.share(value)) * plot.height;
  const description = useBandDescription(bands, yText);

  return (
    <div ref={ref} className="min-w-0">
      <svg
        width={width}
        height={height}
        viewBox={`0 0 ${width} ${height}`}
        role="img"
        aria-label={label}
        aria-describedby={description ? described : undefined}
        className="block max-w-full"
      >
        {description && <desc id={described}>{description}</desc>}
        <defs>
          <clipPath id={clip}>
            <rect x={plot.left} y={plot.top} width={plot.width} height={plot.height} />
          </clipPath>
        </defs>
        {yAxis &&
          ys.ticks.map((tick) => (
            <g key={`y${tick}`} data-tick="y">
              <line
                x1={plot.left}
                x2={plot.left + plot.width}
                y1={py(tick)}
                y2={py(tick)}
                stroke="var(--border)"
              />
              <text
                x={plot.left - TICK_GAP_PX}
                y={py(tick)}
                textAnchor="end"
                dominantBaseline="middle"
                fill="var(--fg-muted)"
                className={TICK_TEXT}
              >
                {yText(tick)}
              </text>
            </g>
          ))}
        {xAxis &&
          xs.ticks.map((tick) => (
            <text
              key={`x${tick}`}
              data-tick="x"
              x={px(tick)}
              y={bottom + 14}
              textAnchor="middle"
              fill="var(--fg-muted)"
              className={TICK_TEXT}
            >
              {xText(tick)}
            </text>
          ))}
        <line
          x1={plot.left}
          x2={plot.left + plot.width}
          y1={bottom}
          y2={bottom}
          stroke="var(--border-strong)"
        />
        {xAxis?.label && (
          <text
            x={plot.left + plot.width / 2}
            y={height - 4}
            textAnchor="middle"
            fill="var(--fg-muted)"
            className="text-fs-2"
          >
            {xAxis.label}
          </text>
        )}
        {yAxis?.label && (
          <text x={4} y={12} fill="var(--fg-muted)" className="text-fs-2">
            {yAxis.label}
          </text>
        )}
        <g clipPath={`url(#${clip})`}>
          {bands.length > 0 && (
            <BandRects bands={bands} left={plot.left} width={plot.width} py={py} />
          )}
          {series.map((s, si) => {
            const x = xsOf(s);
            const pts = s.points
              .map((value, i) => `${px(x[i]).toFixed(1)},${py(value).toFixed(1)}`)
              .join(' ');
            const color = s.color || ACCENT;
            return (
              <g key={s.id ?? si} data-series={s.id}>
                {si === 0 && area && s.points.length > 1 && (
                  <polygon
                    points={`${px(x[0]).toFixed(1)},${bottom} ${pts} ${px(x[x.length - 1]).toFixed(1)},${bottom}`}
                    fill={color}
                    opacity={0.14}
                  />
                )}
                <polyline
                  points={pts}
                  fill="none"
                  stroke={color}
                  strokeDasharray={s.dash}
                  strokeWidth={2.25}
                  strokeLinejoin="round"
                  strokeLinecap="round"
                />
              </g>
            );
          })}
        </g>
        {markers.map((marker) => (
          <circle
            key={`${marker.x},${marker.y}`}
            data-part="chart-marker"
            cx={px(marker.x)}
            cy={py(marker.y)}
            r={5}
            fill={marker.color ?? 'var(--crit)'}
            stroke="var(--panel)"
            strokeWidth={2}
          >
            <title>{marker.label}</title>
          </circle>
        ))}
      </svg>
    </div>
  );
}
