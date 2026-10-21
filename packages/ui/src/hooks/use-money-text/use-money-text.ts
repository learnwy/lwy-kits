import { useCallback } from 'react';
import { formatMinor } from '@learnwy/presentation';
import { useLocaleSettings } from '#ui/hooks/use-locale-settings';

/** What `useMoneyText` writes its amounts in. */
export interface MoneyTextOptions {
  /**
   * The currency or label (a group's, an item's); a label that is no ISO 4217 code follows the
   * number. Unset, the person's currency setting (`useLocaleSettings().currency`).
   */
  currency?: string;
  /**
   * Minor units in one major unit, for a store at its own scale (a page that keeps thousandths
   * passes 1000). Unset, the currency's own (`minorPerMajor`).
   */
  perMajor?: number;
}

/**
 * Writes an amount in minor units for the page's locale with `formatMinor`, in the person's
 * currency setting unless `options.currency` names another: `¥12.50`, `€3.00`, `12.50 pts`.
 */
export function useMoneyText(options: MoneyTextOptions = {}): (minor: number) => string {
  const settings = useLocaleSettings();
  const currency = options.currency ?? settings.currency;
  const { locale } = settings;
  const { perMajor } = options;
  return useCallback(
    (minor: number) => formatMinor(locale, currency, minor, { perMajor }),
    [locale, currency, perMajor],
  );
}
