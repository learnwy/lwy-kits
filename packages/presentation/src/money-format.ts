// Money for reading: an amount in major units written in its currency's own style. An ISO 4217
// code gets its symbol and its minor digits (JPY 0, USD 2, KWD 3); any other label (`pts`) gets a
// grouped number with two decimals and the label after it.
import { currencyCodes } from './locale-settings';

/** Decimals for a label that is not an ISO 4217 code. */
const LABEL_DIGITS = 2;

const codes = new Set(currencyCodes);
const digitsByCurrency = new Map<string, number>();
const formats = new Map<string, Intl.NumberFormat>();

export interface MoneyFormatOptions {
  /** Decimals shown beyond the currency's own, when the value has them (a unit price: 0.215). */
  extraDecimals?: number;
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

function moneyFormat(
  locale: string,
  code: string | undefined,
  decimals: number,
): Intl.NumberFormat {
  const key = `${locale}|${code ?? ''}|${decimals}`;
  let format = formats.get(key);
  if (format === undefined) {
    const digits = currencyDigits(code ?? '', locale);
    format = new Intl.NumberFormat(locale, {
      ...(code === undefined ? {} : { style: 'currency', currency: code }),
      minimumFractionDigits: digits,
      maximumFractionDigits: digits + decimals,
    });
    formats.set(key, format);
  }
  return format;
}

/**
 * `amount` (major units) of `currency` written for `locale`. An ISO 4217 code (in any case) shows
 * its symbol and its own minor digits; any other label shows a grouped number with two decimals
 * and the label after a space (`12.00 pts`), and an empty label the number alone.
 * `extraDecimals` allows that many more decimals when the value has them.
 */
export function formatMoney(
  locale: string,
  currency: string,
  amount: number,
  options: MoneyFormatOptions = {},
): string {
  const extra = Math.max(0, Math.trunc(options.extraDecimals ?? 0));
  if (isCurrencyCode(currency)) {
    return moneyFormat(locale, currency.toUpperCase(), extra).format(amount);
  }
  const number = moneyFormat(locale, undefined, extra).format(amount);
  const label = currency.trim();
  return label === '' ? number : `${number} ${label}`;
}
