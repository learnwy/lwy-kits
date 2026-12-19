import { useCallback, useContext } from 'react';
import { useLocationSearch } from '#ui/hooks/use-location-search';
import { ToolPageContext } from './page-frame.context';
import { PAGE_TAB_PARAM } from './page-frame.helpers';
import type { OpenSectionOptions } from './types';

/**
 * The id of the section a sectioned page's frame shows, for page code that depends on it (the
 * header's examples of the shown tab): the frame's `?tab=` in the query the frame reads, which
 * is `options.search` when the page passes its own to `PageFrame`, else a host's
 * `ToolPageContext` query, else the document's own. A missing or unknown id, and a hidden tool
 * (`active: false`, whose frame reads an idle query), read as the first id, as the frame shows.
 */
export function useSelectedSection<Id extends string>(
  ids: readonly [Id, ...Id[]],
  options: Pick<OpenSectionOptions, 'search'> = {},
): Id {
  const page = useContext(ToolPageContext);
  const own = useLocationSearch();
  if (options.search === undefined && page?.active === false) return ids[0];
  const search = options.search ?? page?.search ?? own;
  const id = search.params.get(PAGE_TAB_PARAM);
  return ids.find((item) => item === id) ?? ids[0];
}

/**
 * Opens one of a sectioned page's tabs from page code (an example that belongs to another
 * section, a link in a result), exactly as selecting the tab does: it writes the frame's
 * `?tab=<id>` to the query the frame reads, which is a host's `ToolPageContext` query when a host
 * mounts the tool, else the document's own, or `options.search` when the page passes its own to
 * `PageFrame`. A hidden tool (`active: false`) and the already open section change nothing. An
 * id that names no section is dropped by the frame, which then shows the first section.
 */
export function useOpenSection(options: OpenSectionOptions = {}): (id: string) => void {
  const page = useContext(ToolPageContext);
  const own = useLocationSearch();
  const search = options.search ?? page?.search ?? own;
  const hidden = options.search === undefined && page?.active === false;
  const replace = (options.history ?? 'replace') === 'replace';
  return useCallback(
    (id: string) => {
      if (hidden || search.params.get(PAGE_TAB_PARAM) === id) return;
      const next = new URLSearchParams(search.params);
      next.set(PAGE_TAB_PARAM, id);
      search.set(next, { replace });
    },
    [hidden, search, replace],
  );
}
