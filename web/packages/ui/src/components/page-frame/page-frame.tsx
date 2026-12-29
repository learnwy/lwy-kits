import { type ReactNode, useEffect, useRef } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { useLocationSearch } from '#ui/hooks/use-location-search';
import { PageHeader } from '#ui/components/page-header';
import { Tabs } from '#ui/components/tabs';
import { PageExamplePicker } from './page-frame.examples';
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
 * sub-features → content. It renders the heading (or, when the host already shows the title, a
 * visually hidden heading and the actions as a sticky header bar), then either the single feature's content, or a tab bar and the selected
 * section. The selected tab lives in the URL as `?tab=<id>`; a missing or unknown id selects
 * the first section, and an unknown id is dropped from the URL without a history entry.
 *
 * The root is `flex min-h-full min-w-0 flex-col` and the content area fills the rest, so
 * natural flow pages scroll cleanly in the outer viewport container while a `SplitPage` still
 * fills short viewports.
 */
/** Resets outer page scroll containers and inner pane scroll containers back to the top. */
function resetFrameScroll(frame: HTMLElement | null) {
  if (!frame) return;
  let parent: HTMLElement | null = frame.parentElement;
  while (parent) {
    if (parent.scrollTop !== 0) parent.scrollTop = 0;
    parent = parent.parentElement;
  }
  if (typeof document !== 'undefined' && document.scrollingElement) {
    if (document.scrollingElement.scrollTop !== 0) {
      document.scrollingElement.scrollTop = 0;
    }
  }
  for (const pane of frame.querySelectorAll<HTMLElement>('[data-scroll-pane], [role="tabpanel"]')) {
    if (pane.scrollTop !== 0) pane.scrollTop = 0;
  }
  for (const node of frame.querySelectorAll<HTMLElement>('*')) {
    if (node.scrollTop > 0) node.scrollTop = 0;
  }
}

export function PageFrame<Id extends string = string>(props: PageFrameProps<Id>) {
  const { title, description, status, tabHistory = 'replace', tabsLabel, examples } = props;
  const frameRef = useRef<HTMLDivElement>(null);
  // The example picker leads the actions, so framed it is at the start of the header bar.
  const actions =
    examples || props.actions ? (
      <>
        {examples && <PageExamplePicker {...examples} />}
        {props.actions}
      </>
    ) : undefined;
  const documentSearch = useLocationSearch();
  const search = props.search ?? documentSearch;
  const { t } = useI18n(pageFrameMessages);
  const hostTitle = props.hostTitle ?? isEmbeddedSearch(search.params);
  const sections = props.sections ?? [];
  const tabbed = props.sections !== undefined && showsTabs(sections);
  const unknownTab = tabbed && namesUnknownSection(sections, search.params);
  const selectedTab = tabbed ? (selectedSection(sections, search.params) ?? sections[0]) : null;
  const activeTabId = selectedTab?.id ?? null;

  useEffect(() => {
    if (!unknownTab) return;
    const next = new URLSearchParams(search.params);
    next.delete(PAGE_TAB_PARAM);
    search.set(next, { replace: true });
  }, [unknownTab, search]);

  useEffect(() => {
    if (activeTabId === null) return;
    resetFrameScroll(frameRef.current);
  }, [activeTabId]);

  // Framed, the host's breadcrumb shows the title, so the heading stays for assistive technology
  // only and the actions become the page's header bar (`page-frame.css`): the content column's
  // width, sticky at the top with the page background behind it.
  const header = hostTitle ? (
    <>
      <h1 className="sr-only">{title}</h1>
      {actions && (
        <div className="lwy-page-bar" data-part="page-bar">
          {actions}
        </div>
      )}
    </>
  ) : (
    <PageHeader title={title} subtitle={description} actions={actions} />
  );

  let body: ReactNode;
  // `status={error && <Failed />}` passes `false` while there is nothing to report.
  const showsStatus = status !== undefined && status !== null && status !== false;
  if (showsStatus) {
    body = status;
  } else if (props.sections === undefined) {
    body = props.children;
  } else if (!tabbed) {
    body = sections[0]?.render();
  } else {
    const selected = selectedTab ?? sections[0];
    body = (
      <Tabs
        label={tabsLabel ?? (typeof title === 'string' ? title : t('pageFrame.tabs'))}
        items={sections.map(({ id, label }) => ({ id, label }))}
        active={selected.id}
        onSelect={(id) => {
          resetFrameScroll(frameRef.current);
          if (id === selected.id) return;
          search.set(searchWithSection(search.params, sections, id), {
            replace: tabHistory === 'replace',
          });
        }}
        listClassName="lwy-page-tabs"
        panelClassName="flex min-h-0 min-w-0 flex-1 flex-col"
      >
        {selected.render()}
      </Tabs>
    );
  }

  // `data-page-bar` and `data-page-tabs` publish the space the header bar and the tab row take
  // (`page-frame.css`), which a content-height page subtracts when it fits its workbench.
  const showsTabRow = tabbed && !showsStatus;
  return (
    <div
      ref={frameRef}
      className="lwy-page-frame relative flex min-h-full min-w-0 flex-col"
      data-page-bar={hostTitle && actions ? '' : undefined}
      data-page-tabs={showsTabRow ? '' : undefined}
    >
      {header}
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">{body}</div>
    </div>
  );
}
