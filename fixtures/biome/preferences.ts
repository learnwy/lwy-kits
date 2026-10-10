// Fixture for `make check`: Biome with `biome/biome.json` must leave this file unchanged and
// report nothing, and `tsc` with `tsconfig/tsconfig.json` must accept it.

export type Mode = 'light' | 'dark' | 'system';

export interface Preferences {
  readonly mode: Mode;
  readonly palette: string;
}

const MODES: readonly Mode[] = ['light', 'dark', 'system'];

export function parseMode(value: string | null, fallback: Mode = 'system'): Mode {
  return MODES.find((mode) => mode === value) ?? fallback;
}

export function describe(preferences: Preferences): string {
  const parts = [`mode=${preferences.mode}`, `palette=${preferences.palette}`];
  return parts.join('&');
}
