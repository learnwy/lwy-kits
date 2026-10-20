import { parsePresentationHint } from '@learnwy/presentation';
import type { PageSection } from './types';

/** The query parameter that holds a sectioned page's selected tab. */
export const PAGE_TAB_PARAM = 'tab';

/** Whether the page shows a tab bar: only with two or more sections. */
export function showsTabs(sections: readonly PageSection[]): boolean {
  return sections.length >= 2;
}

/** The selected section: the one `?tab=` names, else the first (missing or unknown id). */
export function selectedSection<S extends PageSection>(
  sections: readonly S[],
  params: URLSearchParams,
): S | undefined {
  const id = params.get(PAGE_TAB_PARAM);
  return sections.find((section) => section.id === id) ?? sections[0];
}

/** Whether `?tab=` is present but names no section, so the URL should drop it. */
export function namesUnknownSection(
  sections: readonly PageSection[],
  params: URLSearchParams,
): boolean {
  const id = params.get(PAGE_TAB_PARAM);
  return id !== null && !sections.some((section) => section.id === id);
}

/**
 * The query string with `id` selected, keeping every other parameter. The first section is the
 * default and leaves no `tab` parameter, so a page's plain URL opens it.
 */
export function searchWithSection(
  params: URLSearchParams,
  sections: readonly PageSection[],
  id: string,
): URLSearchParams {
  const next = new URLSearchParams(params);
  if (id === sections[0]?.id) next.delete(PAGE_TAB_PARAM);
  else next.set(PAGE_TAB_PARAM, id);
  return next;
}

/** Whether the document carries the host's embedded presentation hint (`embedded=1`). */
export function isEmbeddedSearch(params: URLSearchParams): boolean {
  return parsePresentationHint(params.toString()) !== null;
}
