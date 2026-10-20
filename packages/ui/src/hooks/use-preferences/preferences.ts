import { isPreferenceValue, preferenceDefaults } from '@learnwy/presentation';
import { kitStorageKeys, type StorageKey } from '#ui/hooks/use-local-storage';
import type { PresentationHint, Preferences, PreferenceStorage } from './types';

// The vocabulary (choices, defaults, hint grammar, locale resolution) lives in
// `@learnwy/presentation`; this store owns which registry key holds each preference and the
// persistence policy.
const keys: Record<keyof Preferences, StorageKey> = {
  mode: kitStorageKeys.theme,
  palette: kitStorageKeys.palette,
  layout: kitStorageKeys.layout,
  language: kitStorageKeys.language,
  region: kitStorageKeys.region,
  timeZone: kitStorageKeys.timeZone,
  currency: kitStorageKeys.currency,
  measurement: kitStorageKeys.measurement,
  temperature: kitStorageKeys.temperature,
  hourCycle: kitStorageKeys.hourCycle,
  weekStart: kitStorageKeys.weekStart,
};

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
    ownsKey: (key: string | null) =>
      key === null || (Object.values(keys) as string[]).includes(key),
  };
}
