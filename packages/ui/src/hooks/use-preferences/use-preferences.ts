import { useEffect, useSyncExternalStore } from 'react';
import { createPreferenceStore, preferenceDefaults } from './preferences';
import type { PreferenceStorage } from './types';

function browserStorage(): PreferenceStorage | undefined {
  try { return window.localStorage; } catch { return undefined; }
}
const store = createPreferenceStore(browserStorage());
let subscriptions = 0;
function receiveStorage(event: StorageEvent) { if (store.ownsKey(event.key)) store.refresh(); }
function subscribe(listener: () => void) {
  const unsubscribe = store.subscribe(listener);
  if (subscriptions++ === 0) window.addEventListener('storage', receiveStorage);
  return () => {
    unsubscribe();
    if (--subscriptions === 0) window.removeEventListener('storage', receiveStorage);
  };
}

export function usePreferences() {
  const preferences = useSyncExternalStore(subscribe, store.getSnapshot, () => preferenceDefaults);
  return { ...preferences, setPreference: store.set };
}

/** The app shell owns applying harmless presentation preferences to the document. */
export function usePreferenceAppearance() {
  const preferences = usePreferences();
  useEffect(() => {
    const root = document.documentElement;
    if (preferences.mode === 'system') root.removeAttribute('data-theme');
    else root.dataset.theme = preferences.mode;
    root.dataset.palette = preferences.palette;
    root.dataset.layout = preferences.layout;
  }, [preferences.mode, preferences.palette, preferences.layout]);
  return preferences;
}
