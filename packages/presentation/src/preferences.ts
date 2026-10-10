// The presentation vocabulary shared by every lwy web surface: the closed preference choices,
// the embedded presentation hint grammar, and locale resolution. Framework-free, so React apps
// (through `@lwy/ui`) and vanilla pages validate against the same lists.
import type { Locale, PresentationHint, Preferences } from './types';

export type * from './types';

export const preferenceDefaults: Readonly<Preferences> = {
  mode: 'system',
  palette: 'cobalt',
  layout: 'workspace',
  language: 'system',
};
/** The closed vocabulary of every preference; storage and embedded hints are validated against it. */
export const preferenceChoices = {
  mode: ['system', 'light', 'dark'],
  palette: ['cobalt', 'tide', 'slate', 'plum'],
  layout: ['workspace', 'focus'],
  language: ['system', 'en', 'zh-CN'],
} as const;
/** Query parameter names of the embedded presentation hint. */
export const presentationHintParameters: Readonly<Record<keyof PresentationHint, string>> = {
  mode: 'mode',
  palette: 'palette',
  language: 'lang',
};

export function isPreferenceValue<K extends keyof Preferences>(
  name: K,
  value: unknown,
): value is Preferences[K] {
  return (
    typeof value === 'string' && (preferenceChoices[name] as readonly string[]).includes(value)
  );
}

/**
 * Reads the host's presentation hint from a document query string. A document is embedded only
 * when it carries `embedded=1`; otherwise there is no hint (`null`). Unknown or missing values
 * are ignored individually, so a newer host cannot break an older receiver.
 */
export function parsePresentationHint(search: string): PresentationHint | null {
  const params = new URLSearchParams(search);
  if (params.get('embedded') !== '1') return null;
  const hint: PresentationHint = {};
  for (const name of Object.keys(presentationHintParameters) as (keyof PresentationHint)[]) {
    const value = params.get(presentationHintParameters[name]);
    if (isPreferenceValue(name, value)) Object.assign(hint, { [name]: value });
  }
  return hint;
}

export function resolveLocale(language: Preferences['language'], systemLanguage: string): Locale {
  if (language !== 'system') return language;
  return /^zh(?:-|$)/i.test(systemLanguage) ? 'zh-CN' : 'en';
}
