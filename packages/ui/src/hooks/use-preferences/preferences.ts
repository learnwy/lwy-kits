import type { PresentationHint, Preferences, PreferenceStorage } from './types';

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
const keys: Record<keyof Preferences, string> = {
  mode: 'lwy-theme',
  palette: 'lwy-palette',
  layout: 'lwy-layout',
  language: 'lwy-language',
};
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

/**
 * With a hint, the document is embedded: the hint overrides stored values for this store's
 * lifetime, and no choice (hinted or made inside the embedded document) is written to storage.
 */
export function createPreferenceStore(
  storage?: PreferenceStorage,
  hint: PresentationHint | null = null,
) {
  const local: Partial<Preferences> = {};
  let snapshot: Readonly<Preferences> = read();
  const listeners = new Set<() => void>();

  function read(): Readonly<Preferences> {
    const values = { ...preferenceDefaults };
    for (const name of Object.keys(keys) as (keyof Preferences)[]) {
      try {
        const raw: unknown = JSON.parse(storage?.getItem(keys[name]) ?? 'null');
        if (isPreferenceValue(name, raw)) Object.assign(values, { [name]: raw });
      } catch {
        /* Blocked or malformed preferences use their declared defaults. */
      }
    }
    return Object.freeze({ ...values, ...hint, ...local });
  }
  function publish(next: Readonly<Preferences>) {
    if ((Object.keys(keys) as (keyof Preferences)[]).every((name) => next[name] === snapshot[name]))
      return;
    snapshot = next;
    for (const listener of listeners) listener();
  }
  return {
    getSnapshot: () => snapshot,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    set<K extends keyof Preferences>(name: K, value: Preferences[K]) {
      if (!isPreferenceValue(name, value)) return;
      if (hint) Object.assign(local, { [name]: value });
      publish(Object.freeze({ ...snapshot, [name]: value }));
      if (hint) return;
      try {
        storage?.setItem(keys[name], JSON.stringify(value));
      } catch {
        /* Keep the choice in memory. */
      }
    },
    refresh: () => publish(read()),
    ownsKey: (key: string | null) => key === null || Object.values(keys).includes(key),
  };
}

export function resolveLocale(
  language: Preferences['language'],
  systemLanguage: string,
): 'en' | 'zh-CN' {
  if (language !== 'system') return language;
  return /^zh(?:-|$)/i.test(systemLanguage) ? 'zh-CN' : 'en';
}
