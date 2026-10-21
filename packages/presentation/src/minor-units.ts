// Money kept as whole minor units (cents, fen, fils): the scale a currency writes, the step a
// split divides in, the conversion from a typed major amount, and the text for reading. Exact
// typed input and plain decimal text are `parseDecimal` / `decimalText` (`decimal.ts`).
import { currencyDigits, formatMoney, type MoneyFormatOptions } from './money-format';
import { numberFormat } from './number-format';

/**
 * Minor units in one major unit of `currency`, from its ISO 4217 digits: 100 for a cent or a
 * fen, 1 for a yen or a won, 1000 for a fils; 100 for a label that is not a currency code.
 */
export function minorPerMajor(currency: string): number {
  return 10 ** currencyDigits(currency);
}

/**
 * A major amount (yuan, dollars) as whole minor units, `perMajor` of them in one major unit.
 * The product of a decimal fraction and 100 can land a hair off (0.29 × 100 = 28.999…);
 * rounding takes it to the minor unit.
 */
export function toMinor(major: number, perMajor: number): number {
  return Math.round(major * perMajor);
}

/**
 * The decimals `currency` writes, at most `scale` (the decimals a store keeps): yen 0, euro 2,
 * dinar 3 when the store keeps thousandths, 2 when it keeps hundredths.
 */
export function currencyPlaces(currency: string, scale: number): number {
  return Math.min(scale, currencyDigits(currency));
}

/**
 * Stored units (at `scale` decimals) in the smallest amount `currency` writes: at scale 3, 1 for
 * a dinar's fils, 10 for a cent, 1000 for a whole yen. A split divides in this step so every
 * share is an amount the currency writes.
 */
export function minorStep(currency: string, scale: number): number {
  return 10 ** (scale - currencyPlaces(currency, scale));
}

/** How `formatMinor` reads its amount. */
export interface MinorFormatOptions extends MoneyFormatOptions {
  /** Minor units in one major unit (default `minorPerMajor(currency)`), for a store at its own scale. */
  perMajor?: number;
}

/** `minor` units of `currency` written for `locale` with `formatMoney` (`$1,234.50`, `¥1,235`). */
export function formatMinor(
  locale: string,
  currency: string,
  minor: number,
  options: MinorFormatOptions = {},
): string {
  const { perMajor = minorPerMajor(currency), ...money } = options;
  return formatMoney(locale, currency, minor / perMajor, money);
}

/**
 * A major amount written short, with no currency sign, for a chart axis (`1.2M`, `500K`): the
 * locale's compact notation with at most one decimal.
 */
export function compactAmount(locale: string, major: number): string {
  return numberFormat(locale, { notation: 'compact', maximumFractionDigits: 1 }).format(major);
}
