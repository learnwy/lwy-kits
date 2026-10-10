import { useEffect, useSyncExternalStore } from 'react';
import { parsePresentationHint, preferenceDefaults } from '@lwy/presentation';
import { createPreferenceStore } from './preferences';
import type { PresentationHint, PreferenceStorage } from './types';

function browserStorage(): PreferenceStorage | undefined {
  try {
    return window.localStorage;
  } catch {
    return undefined;
  }
}
/** An embedded document's hint is read once: it holds for the document's lifetime. */
function documentHint(): PresentationHint | null {
  try {
    return parsePresentationHint(window.location.search);
  } catch {
    return null;
  }
}
const store = createPreferenceStore(browserStorage(), documentHint());
let subscriptions = 0;
function receiveStorage(event: StorageEvent) {
  if (store.ownsKey(event.key)) store.refresh();
}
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
