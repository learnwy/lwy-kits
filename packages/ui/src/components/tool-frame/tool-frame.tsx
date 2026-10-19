import { createContext, useContext } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import type { SearchParamsAdapter } from '#ui/hooks/use-location-search';
import { PageFrame } from '#ui/components/page-frame';
import { toolFrameMessages } from './tool-frame.strings';
import type { ToolFrameProps, ToolPage } from './types';

/**
 * Set by a host that mounts several tools around each one (the web app's Tools page): its
 * wording, whether it is the routed tool, and the router's query. A standalone tool page has
 * none and passes its title and description to `ToolFrame` directly.
 */
export const ToolPageContext = createContext<ToolPage | null>(null);

/** A hidden tool's query: empty and unwritable, so it never rewrites the routed tool's `?tab=`. */
const idleSearch: SearchParamsAdapter = { params: new URLSearchParams(), set: () => {} };

/** The badge beside a tool's heading: the tool computes in the page and saves nothing typed. */
export function ToolLocalNote() {
  const { t } = useI18n(toolFrameMessages);
  return <span className="lwy-tool-local">{t('On-device · no input saved')}</span>;
}

/**
 * A developer tool's page on the shared `PageFrame`: the tool's title and description, the
 * on-device note as the page action, then the tool directly, or its sections as tabs when it has
 * two or more. Inside a `ToolPageContext` the context supplies the wording and the query (a
 * hidden tool gets an idle one); without it, `title`/`description` props and the document's
 * own query apply.
 */
export function ToolFrame(props: ToolFrameProps) {
  const page = useContext(ToolPageContext);
  const common = {
    title: props.title ?? page?.title ?? '',
    description: props.description ?? page?.description,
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
