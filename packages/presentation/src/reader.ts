// Bootstrap for vanilla pages (the offline learning readers) that load the generated
// `tokens.css` instead of `@learnwy/ui`. It applies the host's presentation hint to the document the
// way `usePreferenceAppearance` does for React apps. An embedded page never touches storage; a
// page opened standalone (no hint) may keep its own appearance choice through
// `startStandaloneTheme`, with the storage the page passes in.
import { isPreferenceValue, parsePresentationHint, resolveLocale } from './preferences';
import type { AppearanceMode, Locale, PresentationHint } from './types';

/** What a vanilla page learned from its document URL. */
export interface ReaderPresentation {
  /** The validated hint, or `null` when the document was not opened with `embedded=1`. */
  hint: PresentationHint | null;
  /** The locale the host asked for; `undefined` keeps the page's own language. */
  locale: Locale | undefined;
}

/**
 * `mode` sets `data-theme` (`system` removes it, leaving `prefers-color-scheme` to the tokens);
 * `palette` sets `data-palette` only when hinted.
 */
export function applyPresentationHint(root: HTMLElement, hint: PresentationHint | null): void {
  if (hint?.mode === 'light' || hint?.mode === 'dark') root.dataset.theme = hint.mode;
  else root.removeAttribute('data-theme');
  if (hint?.palette) root.dataset.palette = hint.palette;
}

/** The locale a hint asks for, with `system` resolved against the platform language. */
export function hintedLocale(
  hint: PresentationHint | null,
  systemLanguage: string,
): Locale | undefined {
  return hint?.language ? resolveLocale(hint.language, systemLanguage) : undefined;
}

/** Reads the hint from `search`, applies its appearance to `root`, and returns what it asked for. */
export function startReaderPresentation(
  root: HTMLElement,
  search: string,
  systemLanguage: string,
): ReaderPresentation {
  const hint = parsePresentationHint(search);
  applyPresentationHint(root, hint);
  return { hint, locale: hintedLocale(hint, systemLanguage) };
}

/** The key the web app stores the global language under (`@learnwy/ui`'s `kitStorageKeys.language`). */
export const GLOBAL_LANGUAGE_KEY = 'lwy-language';

/**
 * The reader's locale. Language is a person-wide setting, never a reader's own: embedded, the
 * host's hint decides (`system` when it names none); opened on its own, the global language the
 * web app stored on this origin decides (`system` when unset, invalid, or unreadable). `system`
 * resolves against the platform language the page's entry read once.
 */
export function readerLocale(
  hint: PresentationHint | null,
  storage: Pick<ReaderThemeStorage, 'getItem'> | undefined,
  systemLanguage: string,
): Locale {
  if (hint) return resolveLocale(hint.language ?? 'system', systemLanguage);
  let stored: unknown;
  try {
    const raw = storage?.getItem(GLOBAL_LANGUAGE_KEY);
    stored = raw ? JSON.parse(raw) : undefined;
  } catch {
    // Unreadable storage or malformed JSON leaves the system language.
  }
  return resolveLocale(isPreferenceValue('language', stored) ? stored : 'system', systemLanguage);
}

/** The part of `Storage` a standalone reader needs; reads and writes may throw. */
export interface ReaderThemeStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** A standalone reader's appearance choice: `system` follows `prefers-color-scheme` live. */
export interface StandaloneTheme {
  /** The choice in effect. */
  readonly mode: AppearanceMode;
  /** Applies `mode` to the document and stores it; a storage failure keeps it for this page. */
  set(mode: AppearanceMode): void;
}

/**
 * For a reader opened without a host hint: applies the stored appearance (`system` when nothing
 * valid is stored or storage is unavailable) and returns the control that changes it. `key` is
 * the reader's own storage key, so each reader keeps its own choice. Call it only when
 * `startReaderPresentation` reported no hint; an embedded reader follows its host.
 */
export function startStandaloneTheme(
  root: HTMLElement,
  storage: ReaderThemeStorage | undefined,
  key: string,
): StandaloneTheme {
  let mode: AppearanceMode = 'system';
  try {
    const stored = storage?.getItem(key);
    if (isPreferenceValue('mode', stored)) mode = stored;
  } catch {
    // Unavailable storage (privacy mode, file origin policy) leaves the system appearance.
  }
  applyPresentationHint(root, { mode });
  return {
    get mode() {
      return mode;
    },
    set(next) {
      mode = next;
      applyPresentationHint(root, { mode });
      try {
        storage?.setItem(key, mode);
      } catch {
        // The choice still applies to this page.
      }
    },
  };
}
