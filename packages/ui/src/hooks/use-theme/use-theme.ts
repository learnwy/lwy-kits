// useTheme — theme mode (system | light | dark), persisted, stamps data-theme on <html>.
// Mirrors the old vanilla theme control so behavior is identical.
import { useCallback, useEffect } from 'react';
import { usePreferences } from '../use-preferences';

export type ThemeMode = 'system' | 'light' | 'dark';
const NEXT: Record<ThemeMode, ThemeMode> = { system: 'light', light: 'dark', dark: 'system' };

export function useTheme() {
  const { mode, setPreference } = usePreferences();

  const apply = useCallback((m: ThemeMode) => {
    const root = document.documentElement;
    if (m === 'system') root.removeAttribute('data-theme');
    else root.setAttribute('data-theme', m);
  }, []);

  useEffect(() => apply(mode), [apply, mode]);

  const set = useCallback(
    (m: ThemeMode) => {
      setPreference('mode', m);
      apply(m);
    },
    [setPreference, apply],
  );
  const toggle = useCallback(() => {
    set(NEXT[mode]);
  }, [mode, set]);

  return { mode, set, toggle, apply };
}
