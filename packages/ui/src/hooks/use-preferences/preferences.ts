import type { Preferences, PreferenceStorage } from './types';

export const preferenceDefaults: Readonly<Preferences> = { mode: 'system', palette: 'cobalt', layout: 'workspace', language: 'system' };
const choices = {
  mode: ['system', 'light', 'dark'], palette: ['cobalt', 'tide', 'slate', 'plum'],
  layout: ['workspace', 'focus'], language: ['system', 'en', 'zh-CN'],
} as const;
const keys: Record<keyof Preferences, string> = { mode: 'lwy-theme', palette: 'lwy-palette', layout: 'lwy-layout', language: 'lwy-language' };

export function createPreferenceStore(storage?: PreferenceStorage) {
  let snapshot: Readonly<Preferences> = read();
  const listeners = new Set<() => void>();

  function read(): Readonly<Preferences> {
    const values = { ...preferenceDefaults };
    for (const name of Object.keys(keys) as (keyof Preferences)[]) {
      try {
        const raw: unknown = JSON.parse(storage?.getItem(keys[name]) ?? 'null');
        if (typeof raw === 'string' && (choices[name] as readonly string[]).includes(raw)) {
          Object.assign(values, { [name]: raw });
        }
      } catch { /* Blocked or malformed preferences use their declared defaults. */ }
    }
    return Object.freeze(values);
  }
  function publish(next: Readonly<Preferences>) {
    if ((Object.keys(keys) as (keyof Preferences)[]).every(name => next[name] === snapshot[name])) return;
    snapshot = next;
    listeners.forEach(listener => listener());
  }
  return {
    getSnapshot: () => snapshot,
    subscribe(listener: () => void) { listeners.add(listener); return () => { listeners.delete(listener); }; },
    set<K extends keyof Preferences>(name: K, value: Preferences[K]) {
      if (!(choices[name] as readonly string[]).includes(value)) return;
      publish(Object.freeze({ ...snapshot, [name]: value }));
      try { storage?.setItem(keys[name], JSON.stringify(value)); } catch { /* Keep the choice in memory. */ }
    },
    refresh: () => publish(read()),
    ownsKey: (key: string | null) => key === null || Object.values(keys).includes(key),
  };
}

export function resolveLocale(language: Preferences['language'], systemLanguage: string): 'en' | 'zh-CN' {
  if (language !== 'system') return language;
  return /^zh(?:-|$)/i.test(systemLanguage) ? 'zh-CN' : 'en';
}
