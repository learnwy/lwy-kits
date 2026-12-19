import { useCallback, useEffect, useState } from 'react';
import {
  formatList,
  type ListFormatOptions,
  type Locale,
  resolveLocale,
  type TranslationDictionary,
  type TranslationParameters,
  translate,
} from '@learnwy/presentation';
import { usePreferences } from '#ui/hooks/use-preferences';

/**
 * The page's locale (the language preference, or the system language under `system`), for
 * wording that comes from `Intl` rather than a catalog, e.g. dates and relative times.
 */
export function useLocale(): Locale {
  const { language } = usePreferences();
  return resolveLocale(language, useSystemLanguage());
}

/** The platform language tag, following its `languagechange`. */
export function useSystemLanguage(): string {
  const [systemLanguage, setSystemLanguage] = useState(() =>
    typeof navigator === 'undefined' ? 'en' : navigator.language,
  );
  useEffect(() => {
    const changed = () => setSystemLanguage(navigator.language);
    window.addEventListener('languagechange', changed);
    return () => window.removeEventListener('languagechange', changed);
  }, []);
  return systemLanguage;
}

export function useI18n<D extends TranslationDictionary>(dictionary: D) {
  const { language, setPreference } = usePreferences();
  const locale = useLocale();
  const t = useCallback(
    (key: keyof D & string, parameters?: TranslationParameters) =>
      translate(locale, dictionary, key, parameters),
    [locale, dictionary],
  );
  /** `items` as one phrase in the page's locale ("a, b, and c"), for a list inside a sentence. */
  const list = useCallback(
    (items: readonly string[], options?: ListFormatOptions) => formatList(items, locale, options),
    [locale],
  );
  return {
    locale,
    language,
    setLanguage: (next: typeof language) => setPreference('language', next),
    t,
    list,
  };
}
