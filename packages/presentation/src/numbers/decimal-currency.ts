import { divideHalfUp } from './integer-division';
import { type DisplayNumberUnit, numberFormat } from './number-format';

/** Intl needs a negative zero to place the sign on an amount such as -0.01. */
function signedWhole(whole: bigint, negative: boolean): bigint | number {
  if (!negative) return whole;
  return whole === 0n ? -0 : -whole;
}

/** A signed decimal in major units, rounded half-up to the currency's minor unit.
 * The full display always has two decimals. Auto also supplies the locale's compact
 * currency display at three significant digits once the amount reaches a compact unit.
 * A malformed decimal or invalid currency or locale identifier returns null.
 */
export function formatDecimalCurrency(
  rawDecimal: string,
  currency: string,
  locale: string,
  options: { unit?: DisplayNumberUnit } = {},
): { display: string; exact: string } | null {
  const match = /^([+-]?)(\d*)(?:\.(\d*))?$/.exec(rawDecimal.trim());
  if (!match || !(match[2] || match[3])) return null;

  let standard: Intl.NumberFormat;
  try {
    standard = numberFormat(locale, { style: 'currency', currency });
  } catch (error) {
    if (error instanceof RangeError) return null;
    throw error;
  }
  const places = standard.resolvedOptions().maximumFractionDigits ?? 2;
  const scale = 10n ** BigInt(places);
  const [, sign, integer, fraction = ''] = match;
  // Half-up rounding needs just the first discarded digit, even for a long decimal tail.
  const digits = fraction.slice(0, places + 1).padEnd(places + 1, '0');
  const minor = divideHalfUp(BigInt(integer + digits), 10n);
  const hundredths = divideHalfUp(minor * 100n, scale);
  const negative = sign === '-';
  const exactFormat = numberFormat(locale, {
    style: 'currency',
    currency,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  });
  // Keep the integer as a BigInt, including amounts beyond the floating-point range.
  // Intl supplies the sign, grouping, separators, currency placement and fractional digits.
  const cents = numberFormat(locale, { minimumIntegerDigits: 2, useGrouping: false }).format(
    hundredths % 100n,
  );
  const exact = exactFormat
    .formatToParts(signedWhole(hundredths / 100n, negative))
    .map((part) => (part.type === 'fraction' ? cents : part.value))
    .join('');

  const whole = minor / scale;
  if (options.unit === 'exact' || whole < 1000n) return { display: exact, exact };
  const compact = numberFormat(locale, {
    style: 'currency',
    currency,
    notation: 'compact',
    maximumSignificantDigits: 3,
  });
  // Probe the lower power of ten so significant-digit rounding cannot promote a value
  // just below the locale's first compact unit (for example, 9999.99 in zh-Hans).
  const decade = 10n ** BigInt(whole.toString().length - 1);
  if (!compact.formatToParts(decade).some((part) => part.type === 'compact')) {
    return { display: exact, exact };
  }
  // At 1000 and above, every three-significant-digit rounding midpoint is a whole unit.
  return { display: compact.format(signedWhole(whole, negative)), exact };
}
