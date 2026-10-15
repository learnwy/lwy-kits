// Fixture for `make check`: the i18n plugins (`no-cjk-literal`, `no-handwritten-i18n`) accept
// this call site. Its wording lives in a `<name>.strings.json` catalog; `t` is what `useI18n`
// returns for the dictionary `lwy-i18n` generates from it, and the locale comes from the runtime.
type Key = 'Settings' | '{count} items';
type Translate = (key: Key, parameters?: Readonly<Record<string, number>>) => string;

export function settingsTitle(locale: 'en' | 'zh-CN', t: Translate, count: number): string {
  const items = t('{count} items', { count });
  return locale === 'en' ? `${t('Settings')} (${items})` : t('Settings');
}
