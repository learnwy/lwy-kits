// Money for reading: an amount in major units written in its currency's own style. An ISO 4217
// code gets its symbol and its minor digits (JPY 0, USD 2, KWD 3); any other label (`pts`) gets a
// grouped number with two decimals and the label after it.
import { currencyCodes } from '#presentation/formatting/locale-settings';

/** Decimals for a label that is not an ISO 4217 code. */
const LABEL_DIGITS = 2;

const codes = new Set(currencyCodes);
const digitsByCurrency = new Map<string, number>();
const formats = new Map<string, Intl.NumberFormat>();

export interface MoneyFormatOptions {
  /** Decimals shown beyond the currency's own, when the value has them (a unit price: 0.215). */
  extraDecimals?: number;
  /**
   * `compact` writes the amount short with its sign, for a chart axis or a tight cell
   * (`CN¥500K`, `$1.3M`; zh-CN counts in ten-thousands): the locale's compact notation with at
   * most one decimal. `extraDecimals` does not apply to it.
   */
  notation?: 'standard' | 'compact';
}

/** Whether `code` (in any case) is the ISO 4217 code of a legal tender of the country dataset. */
export function isCurrencyCode(code: string): boolean {
  return codes.has(code.toUpperCase());
}

/**
 * The minor digits of `currency` (JPY 0, USD 2, KWD 3) as `Intl` resolves them for `locale`;
 * two for a label that is not an ISO 4217 code.
 */
export function currencyDigits(currency: string, locale = 'en'): number {
  if (!isCurrencyCode(currency)) return LABEL_DIGITS;
  const code = currency.toUpperCase();
  const key = `${locale}|${code}`;
  let digits = digitsByCurrency.get(key);
  if (digits === undefined) {
    digits =
      new Intl.NumberFormat(locale, { style: 'currency', currency: code }).resolvedOptions()
        .maximumFractionDigits ?? LABEL_DIGITS;
    digitsByCurrency.set(key, digits);
  }
  return digits;
}

/** Decimals at most in compact notation (`CN¥1.3M`). */
const COMPACT_DIGITS = 1;

function moneyFormat(
  locale: string,
  code: string | undefined,
  decimals: number,
  compact: boolean,
): Intl.NumberFormat {
  const key = `${locale}|${code ?? ''}|${decimals}|${compact ? 'compact' : 'standard'}`;
  let format = formats.get(key);
  if (format === undefined) {
    const digits = currencyDigits(code ?? '', locale);
    format = new Intl.NumberFormat(locale, {
      ...(code === undefined ? {} : { style: 'currency', currency: code }),
      ...(compact
        ? { notation: 'compact', minimumFractionDigits: 0, maximumFractionDigits: COMPACT_DIGITS }
        : { minimumFractionDigits: digits, maximumFractionDigits: digits + decimals }),
    });
    formats.set(key, format);
  }
  return format;
}

/**
 * `amount` (major units) of `currency` written for `locale`. An ISO 4217 code (in any case) shows
 * its symbol and its own minor digits; any other label shows a grouped number with two decimals
 * and the label after a space (`12.00 pts`), and an empty label the number alone.
 * `extraDecimals` allows that many more decimals when the value has them; `notation: 'compact'`
 * writes it short (`CN¥500K`, `500K pts`).
 */
export function formatMoney(
  locale: string,
  currency: string,
  amount: number,
  options: MoneyFormatOptions = {},
): string {
  const compact = options.notation === 'compact';
  const extra = compact ? 0 : Math.max(0, Math.trunc(options.extraDecimals ?? 0));
  if (isCurrencyCode(currency)) {
    return moneyFormat(locale, currency.toUpperCase(), extra, compact).format(amount);
  }
  const number = moneyFormat(locale, undefined, extra, compact).format(amount);
  const label = currency.trim();
  return label === '' ? number : `${number} ${label}`;
}
