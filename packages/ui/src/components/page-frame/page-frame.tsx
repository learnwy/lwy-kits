import { type ReactNode, useEffect } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { useLocationSearch } from '#ui/hooks/use-location-search';
import { PageHeader } from '#ui/components/page-header';
import { Tabs } from '#ui/components/tabs';
import {
  isEmbeddedSearch,
  namesUnknownSection,
  PAGE_TAB_PARAM,
  searchWithSection,
  selectedSection,
  showsTabs,
} from './page-frame.helpers';
import { pageFrameMessages } from './page-frame.strings';
import type { PageFrameProps } from './types';

/**
 * The frame every page shares: menu item → page → tabs only when the page has two or more
 * sub-features → content. It renders the heading (or, when the host already shows the title,
 * only the actions), then either the single feature's content, or a tab bar and the selected
 * section. The selected tab lives in the URL as `?tab=<id>`; a missing or unknown id selects
 * the first section, and an unknown id is dropped from the URL without a history entry.
 *
 * The root is `flex h-full min-h-0 flex-col` and the content area fills the rest, so a
 * `SplitPage` works directly inside the page or inside a tab.
 */
export function PageFrame(props: PageFrameProps) {
  const { title, description, actions, status, tabHistory = 'replace', tabsLabel } = props;
  const documentSearch = useLocationSearch();
  const search = props.search ?? documentSearch;
  const { t } = useI18n(pageFrameMessages);
  const hostTitle = props.hostTitle ?? isEmbeddedSearch(search.params);
  const sections = props.sections ?? [];
  const tabbed = props.sections !== undefined && showsTabs(sections);
  const unknownTab = tabbed && namesUnknownSection(sections, search.params);

  useEffect(() => {
    if (!unknownTab) return;
    const next = new URLSearchParams(search.params);
    next.delete(PAGE_TAB_PARAM);
    search.set(next, { replace: true });
  }, [unknownTab, search]);

  const header = hostTitle ? (
    actions && <div className="mb-4 flex flex-wrap items-center justify-end gap-3">{actions}</div>
  ) : (
    <PageHeader title={title} subtitle={description} actions={actions} />
  );

  let body: ReactNode;
  // `status={error && <Failed />}` passes `false` while there is nothing to report.
  if (status !== undefined && status !== null && status !== false) {
    body = status;
  } else if (props.sections === undefined) {
    body = props.children;
  } else if (!tabbed) {
    body = sections[0]?.render();
  } else {
    const selected = selectedSection(sections, search.params) ?? sections[0];
    body = (
      <Tabs
        label={tabsLabel ?? (typeof title === 'string' ? title : t('Sections'))}
        items={sections.map(({ id, label }) => ({ id, label }))}
        active={selected.id}
        onSelect={(id) => {
          if (id === selected.id) return;
          search.set(searchWithSection(search.params, sections, id), {
            replace: tabHistory === 'replace',
          });
        }}
        panelClassName="flex min-h-0 flex-1 flex-col"
      >
        {selected.render()}
      </Tabs>
    );
  }

  return (
    <div className="flex h-full min-h-0 flex-col">
      {header}
      <div className="flex min-h-0 flex-1 flex-col">{body}</div>
    </div>
  );
}
