// useTheme — theme mode (system | light | dark), persisted, stamps data-theme on <html>.
// Mirrors the old vanilla theme control so behavior is identical.
import { useCallback } from 'react';
import { useLocalStorage } from '../use-local-storage';

export type ThemeMode = 'system' | 'light' | 'dark';
const NEXT: Record<ThemeMode, ThemeMode> = { system: 'light', light: 'dark', dark: 'system' };

export function useTheme() {
  const [mode, setMode] = useLocalStorage<ThemeMode>('lwy-theme', 'system');

  const apply = useCallback((m: ThemeMode) => {
    const root = document.documentElement;
    if (m === 'system') root.removeAttribute('data-theme');
    else root.setAttribute('data-theme', m);
  }, []);

  const set = useCallback((m: ThemeMode) => { setMode(m); apply(m); }, [setMode, apply]);
  const toggle = useCallback(() => { setMode((prev) => { const n = NEXT[prev]; apply(n); return n; }); }, [setMode, apply]);

  return { mode, set, toggle, apply };
}
