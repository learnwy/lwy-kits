// The presentation vocabulary shared by every lwy web surface: the closed preference choices,
// the embedded presentation hint grammar, and locale resolution. Framework-free, so React apps
// (through `@learnwy/ui`) and vanilla pages validate against the same lists.
import {
  currencyCodes,
  hourCycles,
  measurementSystems,
  regionCodes,
  temperatureUnits,
  timeZoneIds,
  weekStarts,
} from './formatting/locale-settings';
import type { Locale, Palette, PresentationHint, Preferences } from './types';

export type * from './types';
export * from './translate';
export * from './formatting/list-format';
export * from './formatting/preference-labels';
export * from './formatting/preference-labels.strings';
// Small framework-free helpers pages share: clock faces, duration parts and their wording, numbers
// and byte sizes, exact decimals, money in minor units, integer division and allocation,
// tab- and comma-separated rows, seeded randomness, colours (hex, CSS text, HSL, OKLab, mixing),
// calendar dates, their text, and time zones, bytes as base64/base64url/hex, shell words,
// Markdown table cells, text sizes, row ids, type guards, inert markup, and CSS lengths.
export * from './dates/durations';
export * from './dates/duration-text';
export * from './numbers/number-format';
export * from './numbers/money-format';
export * from './numbers/decimal-currency';
export * from './numbers/decimal';
export * from './numbers/minor-units';
export * from './numbers/integer-division';
export * from './markup/tsv';
export * from './markup/csv';
export * from './numbers/seeded-random';
export * from './color/hex-color';
export * from './color/color-space';
export * from './color/color-mix';
export * from './color/css-color';
export * from './dates/civil-date';
export * from './dates/civil-day';
export * from './dates/civil-day-text';
export * from './dates/zone-time';
export * from './numbers/bytes';
export * from './formatting/shell-words';
export * from './markup/markdown-table';
export * from './dates/text-measure';
export * from './ids';
export * from './guards';
export * from './markup/inert-markup';
export * from './color/css-length';
export * from './formatting/locale-settings';

export const preferenceDefaults: Readonly<Preferences> = {
  mode: 'system',
  palette: 'cobalt',
  layout: 'workspace',
  language: 'system',
  region: 'system',
  timeZone: 'system',
  currency: 'system',
  measurement: 'system',
  temperature: 'system',
  hourCycle: 'system',
  weekStart: 'system',
};
/** The closed vocabulary of every preference; storage and embedded hints are validated against it. */
export const preferenceChoices = {
  mode: ['system', 'light', 'dark'] as const,
  palette: [
    'cobalt',
    'crimson',
    'diamond',
    'classic',
    'emerald',
    'amber',
    'nebula',
    'aurora',
    'sunset',
    'espresso',
  ] as const,
  layout: ['workspace', 'focus'] as const,
  language: ['system', 'en', 'zh-CN'] as const,
  region: ['system', ...regionCodes] as readonly string[],
  timeZone: ['system', ...timeZoneIds] as readonly string[],
  currency: ['system', ...currencyCodes] as readonly string[],
  measurement: ['system', ...measurementSystems] as const,
  temperature: ['system', ...temperatureUnits] as const,
  hourCycle: ['system', ...hourCycles] as const,
  weekStart: ['system', ...weekStarts] as const,
};
/** Query parameter names of the embedded presentation hint. */
export const presentationHintParameters: Readonly<Record<keyof PresentationHint, string>> = {
  mode: 'mode',
  palette: 'palette',
  language: 'lang',
  region: 'region',
  timeZone: 'tz',
  currency: 'currency',
  measurement: 'units',
  temperature: 'temp',
  hourCycle: 'hour',
  weekStart: 'week',
};

export function isPreferenceValue<K extends keyof Preferences>(
  name: K,
  value: unknown,
): value is Preferences[K] {
  return (
    typeof value === 'string' && (preferenceChoices[name] as readonly string[]).includes(value)
  );
}

const legacyPalettes = new Map<string, Palette>([
  ['tide', 'aurora'],
  ['slate', 'classic'],
  ['plum', 'nebula'],
]);

/** Reads a stored or hinted preference, translating legacy palette names to their current IDs. */
export function parsePreferenceValue<K extends keyof Preferences>(
  name: K,
  value: unknown,
): Preferences[K] | undefined {
  const choice =
    name === 'palette' && typeof value === 'string' ? (legacyPalettes.get(value) ?? value) : value;
  return isPreferenceValue(name, choice) ? choice : undefined;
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
    const value = parsePreferenceValue(name, params.get(presentationHintParameters[name]));
    if (value !== undefined) Object.assign(hint, { [name]: value });
  }
  return hint;
}

/**
 * Builds an embedded document's source with the host's presentation hint, the inverse of
 * `parsePresentationHint`: `embedded=1` plus `mode`, `palette`, `lang`, and the regional
 * preferences (`presentationHintParameters`), each only when set to a value of the vocabulary. The document's own query and fragment are preserved; an existing
 * `embedded` parameter, or a hint parameter the hint sets, is replaced rather than duplicated.
 *
 * The hint carries presentation only, never credentials, tokens, or identity.
 */
export function embeddedPath(path: string, presentation: PresentationHint = {}): string {
  const hash = path.indexOf('#');
  const resource = hash < 0 ? path : path.slice(0, hash);
  const fragment = hash < 0 ? '' : path.slice(hash);
  const query = resource.indexOf('?');
  const pathname = query < 0 ? resource : resource.slice(0, query);
  const params = new URLSearchParams(query < 0 ? '' : resource.slice(query + 1));
  params.set('embedded', '1');
  for (const name of Object.keys(presentationHintParameters) as (keyof PresentationHint)[]) {
    const value = presentation[name];
    if (isPreferenceValue(name, value)) params.set(presentationHintParameters[name], value);
  }
  // biome-ignore lint/plugin: embeddedPath is @learnwy/presentation's zero-dep URLSearchParams serializer
  return `${pathname}?${params}${fragment}`;
}

export function resolveLocale(language: Preferences['language'], systemLanguage: string): Locale {
  if (language !== 'system') return language;
  return /^zh(?:-|$)/i.test(systemLanguage) ? 'zh-CN' : 'en';
}
