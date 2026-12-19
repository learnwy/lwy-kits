// Numbers for reading: cached `Intl.NumberFormat` instances (building one costs far more than
// using it), shares as percentages that never claim a false 0% or 100%, significant-digit
// rounding, and byte sizes with the unit labels their base requires (kB vs KiB).

const formats = new Map<string, Intl.NumberFormat>();

/** The `Intl.NumberFormat` for `locale` and `options`, built once and reused. */
export function numberFormat(
  locale: string,
  options: Intl.NumberFormatOptions = {},
): Intl.NumberFormat {
  const key = `${locale}|${JSON.stringify(options)}`;
  let format = formats.get(key);
  if (format === undefined) {
    format = new Intl.NumberFormat(locale, options);
    formats.set(key, format);
  }
  return format;
}

/** Whether a display may use the locale's compact units or must show the full amount. */
export type DisplayNumberUnit = 'auto' | 'exact';

/** A count in the locale's compact units, alongside its full, grouped form. */
export function formatCompactCount(
  value: number | bigint,
  locale: string,
  options: { unit?: DisplayNumberUnit; maximumFractionDigits?: number } = {},
): { display: string; exact: string } {
  const exact = numberFormat(locale).format(value);
  if (options.unit === 'exact' || (value > -1000 && value < 1000)) return { display: exact, exact };
  const display = numberFormat(locale, {
    notation: 'compact',
    maximumFractionDigits: options.maximumFractionDigits ?? 2,
  }).format(value);
  return { display, exact };
}

/** A percentage on the 0–100 scale, with at most one decimal by default. */
export function formatPercent(
  percentValue: number,
  locale: string,
  options: { maximumFractionDigits?: number } = {},
): string {
  return numberFormat(locale, {
    style: 'percent',
    maximumFractionDigits: options.maximumFractionDigits ?? 1,
  }).format(percentValue / 100);
}

/** `value` rounded to `digits` significant digits (`significant(1234.5)` → 1230). */
export function significant(value: number, digits = 3): number {
  if (value === 0 || !Number.isFinite(value)) return value;
  return Number(value.toPrecision(digits));
}

/** The most decimals `formatShare` adds to keep an edge value off 0% or 100%. */
const MAX_SHARE_DECIMALS = 15;

/**
 * Decimals for `value` as a percentage: `decimals`, or as many more as it takes for a value
 * strictly between 0 and 1 not to read as 0% or 100% (0.9996 → 2, for 99.96%).
 */
function shareDecimals(value: number, decimals: number): number {
  if (!(value > 0 && value < 1)) return decimals;
  const percent = value * 100;
  let shown = decimals;
  while (shown < MAX_SHARE_DECIMALS) {
    const rounded = Number(percent.toFixed(shown));
    if (rounded > 0 && rounded < 100) break;
    shown += 1;
  }
  return shown;
}

export interface ShareOptions {
  /** Decimals shown away from the edges. Default 1. */
  decimals?: number;
}

/**
 * A share in [0, 1] as a percentage with one decimal (0.8 → 80%, 1/3 → 33.3%), with more near
 * the edges so a value below 1 never shows as 100% nor one above 0 as 0% (0.9996 → 99.96%).
 */
export function formatShare(
  locale: string,
  value: number,
  { decimals = 1 }: ShareOptions = {},
): string {
  return numberFormat(locale, {
    style: 'percent',
    maximumFractionDigits: shareDecimals(value, decimals),
  }).format(value);
}

/** `si` counts in powers of 1000 (kB, MB); `iec` in powers of 1024 (KiB, MiB). */
export type ByteBase = 'si' | 'iec';

const BYTE_UNITS: Readonly<Record<ByteBase, readonly string[]>> = {
  si: ['B', 'kB', 'MB', 'GB', 'TB', 'PB', 'EB'],
  iec: ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB', 'EiB'],
};

export interface ByteFormatOptions {
  base: ByteBase;
}

/** Fraction digits for a scaled size: three significant digits, whole bytes stay whole. */
const sizeDigits = (value: number) => (value < 10 ? 2 : value < 100 ? 1 : 0);

/**
 * A byte count in the largest unit it fills, about three significant digits, the number written
 * for `locale`: `formatBytes('en', 1536, { base: 'iec' })` is `1.5 KiB`, with `si` `1.54 kB`.
 * Bytes are whole (`950 B`); a size that rounds up to the next unit moves into it (`1 MB`, not
 * `1,000 kB`). The unit symbols are the international ones in every locale.
 */
export function formatBytes(locale: string, bytes: number, { base }: ByteFormatOptions): string {
  const units = BYTE_UNITS[base];
  const step = base === 'si' ? 1000 : 1024;
  const magnitude = Math.abs(bytes);
  if (!Number.isFinite(bytes) || magnitude < step)
    return `${numberFormat(locale, { maximumFractionDigits: 0 }).format(bytes)} ${units[0]}`;
  let index = 1;
  while (index < units.length - 1 && magnitude >= step ** (index + 1)) index += 1;
  let value = magnitude / step ** index;
  const digits = sizeDigits(value);
  if (index < units.length - 1 && Number(value.toFixed(digits)) >= step) {
    index += 1;
    value /= step;
  }
  const shown = numberFormat(locale, { maximumFractionDigits: sizeDigits(value) }).format(
    Math.sign(bytes) * value,
  );
  return `${shown} ${units[index]}`;
}
