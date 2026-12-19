import { useContext } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import type { SearchParamsAdapter } from '#ui/hooks/use-location-search';
import { PageFrame, ToolPageContext } from '#ui/components/page-frame';
import { toolFrameMessages } from './tool-frame.strings';
import type { ToolFrameProps } from './types';

/** A hidden tool's query: empty and unwritable, so it never rewrites the routed tool's `?tab=`. */
const idleSearch: SearchParamsAdapter = {
  params: new URLSearchParams(),
  set: () => {
    /* hidden tools do not mutate the routed query */
  },
};

/** The badge beside a tool's heading: the tool computes in the page and saves nothing typed. */
export function ToolLocalNote() {
  const { t } = useI18n(toolFrameMessages);
  return <span className="lwy-tool-local">{t('toolFrame.localNote')}</span>;
}

/**
 * A developer tool's page on the shared `PageFrame`: the tool's title and description, the
 * page actions (the example picker when the page passes `examples`, then the on-device note),
 * then the tool directly, or its sections as tabs when it has two or more. Framed, the actions
 * are the page's sticky header bar, the picker at its start and the note at its end. Inside a
 * `ToolPageContext` the context supplies the wording and the query (a hidden tool gets an idle
 * one); without it, `title`/`description` props and the document's own query apply. Page code
 * opens a section with `useOpenSection`, which writes the same query.
 */
export function ToolFrame<Id extends string = string>(props: ToolFrameProps<Id>) {
  const page = useContext(ToolPageContext);
  const common = {
    title: props.title ?? page?.title ?? '',
    description: props.description ?? page?.description,
    examples: props.examples,
    actions: <ToolLocalNote />,
    search: page?.active === false ? idleSearch : page?.search,
  };
  if (props.sections)
    return (
      <PageFrame
        {...common}
        sections={props.sections}
        tabsLabel={props.tabsLabel}
        tabHistory={props.tabHistory}
      />
    );
  return <PageFrame {...common}>{props.children}</PageFrame>;
}
