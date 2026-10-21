// The value ranges a `LineChart` shades behind its lines: the shaded rectangles, their legend
// entries, and the sentence that names them in the chart's accessible description.
import { useI18n } from '#ui/hooks/use-i18n';
import { lineChartMessages } from './line-chart.strings';
import type { ChartBand, ChartBandTone } from './types';

/** A band's fill (the tone's soft token) and its edge (the tone itself). */
export function bandColors(tone: ChartBandTone = 'muted'): { fill: string; edge: string } {
  if (tone === 'muted') return { fill: 'var(--panel-2)', edge: 'var(--border-strong)' };
  return { fill: `var(--${tone}-soft)`, edge: `var(--${tone})` };
}

/** A band's bounds, lower first. */
export function bandRange(band: ChartBand): { low: number; high: number } {
  return { low: Math.min(band.from, band.to), high: Math.max(band.from, band.to) };
}

/** The finite band bounds, which an unset y axis covers as it covers the data. */
export function bandValues(bands: readonly ChartBand[]): number[] {
  return bands.flatMap((band) => [band.from, band.to]).filter(Number.isFinite);
}

/** The shaded ranges, across the plot's width; drawn inside its clip, before the lines. */
export function BandRects({
  bands,
  left,
  width,
  py,
}: {
  bands: readonly ChartBand[];
  left: number;
  width: number;
  /** A value's pixel row on the plot. */
  py: (value: number) => number;
}) {
  return (
    <g data-part="chart-bands">
      {bands.map((band, i) => {
        const { low, high } = bandRange(band);
        const top = py(high);
        const bottom = py(low);
        const { fill, edge } = bandColors(band.tone);
        return (
          <rect
            key={band.id ?? i}
            data-band={band.id}
            data-tone={band.tone ?? 'muted'}
            x={left}
            y={top}
            width={width}
            height={Math.max(0, bottom - top)}
            fill={fill}
            stroke={edge}
            strokeOpacity={0.45}
            strokeDasharray="4 3"
          >
            <title>{band.label}</title>
          </rect>
        );
      })}
    </g>
  );
}

/** A band's sample in the legend: a small square in its fill with its edge. */
export function BandSwatch({ tone }: { tone?: ChartBandTone }) {
  const { fill, edge } = bandColors(tone);
  return (
    <svg width="14" height="10" aria-hidden="true" className="flex-none">
      <rect x="0.5" y="0.5" width="13" height="9" rx="2" fill={fill} stroke={edge} />
    </svg>
  );
}

/**
 * The sentence naming every band and its bounds (`format` is the y axis's tick text), for the
 * chart's accessible description; empty without bands.
 */
export function useBandDescription(
  bands: readonly ChartBand[],
  format: (value: number) => string,
): string {
  const { t, list } = useI18n(lineChartMessages);
  if (bands.length === 0) return '';
  const ranges = bands.map((band) => {
    const { low, high } = bandRange(band);
    const from = format(low);
    const to = format(high);
    if (!Number.isFinite(high)) return t('{label}: {from} and above', { label: band.label, from });
    if (!Number.isFinite(low)) return t('{label}: up to {to}', { label: band.label, to });
    return t('{label}: {from} to {to}', { label: band.label, from, to });
  });
  return t('Shaded ranges: {ranges}.', { ranges: list(ranges, { type: 'conjunction' }) });
}
