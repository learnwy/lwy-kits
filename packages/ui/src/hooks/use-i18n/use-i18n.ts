import { useCallback, useEffect, useState } from 'react';
import { resolveLocale } from '@lwy/presentation';
import { usePreferences } from '../use-preferences';
import { translate } from './translate';
import type { TranslationDictionary, TranslationParameters } from './types';

export function useI18n<D extends TranslationDictionary>(dictionary: D) {
  const { language, setPreference } = usePreferences();
  const [systemLanguage, setSystemLanguage] = useState(() =>
    typeof navigator === 'undefined' ? 'en' : navigator.language,
  );
  useEffect(() => {
    const changed = () => setSystemLanguage(navigator.language);
    window.addEventListener('languagechange', changed);
    return () => window.removeEventListener('languagechange', changed);
  }, []);
  const locale = resolveLocale(language, systemLanguage);
  const t = useCallback(
    (key: keyof D & string, parameters?: TranslationParameters) =>
      translate(locale, dictionary, key, parameters),
    [locale, dictionary],
  );
  return {
    locale,
    language,
    setLanguage: (next: typeof language) => setPreference('language', next),
    t,
  };
}
