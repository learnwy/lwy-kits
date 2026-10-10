import type { TranslationDictionary, TranslationParameters } from './types';

/** English source messages remain the fallback; each concern owns its Chinese catalog. */
export function translate<D extends TranslationDictionary>(
  locale: 'en' | 'zh-CN',
  dictionary: D,
  key: keyof D & string,
  parameters?: TranslationParameters,
): string {
  const template =
    locale === 'zh-CN' && Object.prototype.hasOwnProperty.call(dictionary, key)
      ? dictionary[key]
      : key;
  return template.replace(/\{(\w+)\}/g, (token, name: string) =>
    !parameters || !Object.prototype.hasOwnProperty.call(parameters, name)
      ? token
      : String(parameters[name]),
  );
}
