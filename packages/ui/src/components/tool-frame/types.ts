import type { ReactNode } from 'react';
import type { HistoryMode, SearchParamsAdapter } from '#ui/hooks/use-location-search';
import type { PageSection } from '#ui/components/page-frame';

/** The tool page a `ToolFrame` heads, set by a host that mounts several tools (the web app). */
export interface ToolPage {
  title: string;
  description: string;
  /** The routed tool reads and writes `?tab=`; a kept-alive hidden one must not. */
  active: boolean;
  /** The query the routed tool's tab lives in, such as a router's. Unset, the document's own. */
  search?: SearchParamsAdapter;
}

interface ToolFrameCommonProps {
  /** The heading. Unset, the surrounding `ToolPageContext`'s title. */
  title?: string;
  /** One line under the heading. Unset, the surrounding `ToolPageContext`'s description. */
  description?: string;
}

/** A tool with one feature: its content directly. */
export interface SingleToolFrameProps extends ToolFrameCommonProps {
  children: ReactNode;
  sections?: never;
}

/** A tool with sections, shown as tabs when there are two or more. */
export interface SectionedToolFrameProps extends ToolFrameCommonProps {
  sections: readonly PageSection[];
  children?: never;
  /** Accessible name of the tab list. */
  tabsLabel?: string;
  /** How selecting a tab enters history; `replace` by default. */
  tabHistory?: HistoryMode;
}

export type ToolFrameProps = SingleToolFrameProps | SectionedToolFrameProps;
