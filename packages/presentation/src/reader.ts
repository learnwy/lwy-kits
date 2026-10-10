// Bootstrap for vanilla pages (the offline learning readers) that load the generated
// `tokens.css` instead of `@lwy/ui`. It applies the host's presentation hint to the document the
// way `usePreferenceAppearance` does for React apps, and never reads or writes storage.
import { parsePresentationHint, resolveLocale } from './preferences';
import type { Locale, PresentationHint } from './types';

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
