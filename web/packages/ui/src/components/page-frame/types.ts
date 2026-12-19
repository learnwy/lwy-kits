import type { ReactNode } from 'react';
import type { HistoryMode, SearchParamsAdapter } from '#ui/hooks/use-location-search';

/** One sub-feature of a page: a tab when the page has two or more. */
export interface PageSection<T extends string = string> {
  /** Stable id, kept in the URL as `?tab=<id>`. */
  id: T;
  /** The tab's label. */
  label: ReactNode;
  /** Renders the section; only the selected section is rendered. */
  render: () => ReactNode;
}

/** The tool page a `ToolFrame` heads, set by a host that mounts several tools (the web app). */
export interface ToolPage {
  title: string;
  description: string;
  /** The routed tool reads and writes `?tab=`; a kept-alive hidden one must not. */
  active: boolean;
  /** The query the routed tool's tab lives in, such as a router's. Unset, the document's own. */
  search?: SearchParamsAdapter;
}

/** What `useOpenSection` writes to, when it is not the frame's usual query. */
export interface OpenSectionOptions {
  /** The query the page passes to `PageFrame`'s `search`. Unset, the one `ToolFrame` reads. */
  search?: SearchParamsAdapter;
  /** How opening enters history; `replace` by default, as `tabHistory` is. */
  history?: HistoryMode;
}

/** One named example a page can load: its id and its label in the page's language. */
export interface ToolExample<Id extends string = string> {
  id: Id;
  label: string;
}

/**
 * The example picker in a page's header (`PageFrame`'s and `ToolFrame`'s `examples`): the
 * examples the page offers, the one its input currently holds (unset when the input is the
 * reader's own), and what loading one does.
 */
export interface ToolExamples<Id extends string = string> {
  items: readonly ToolExample<Id>[];
  /** The loaded example; unset, the picker shows its prompt. */
  value?: Id;
  /** Called with the chosen example's id; the page loads it into its input. */
  onChange: (id: Id) => void;
  /** The picker's accessible name. Unset, the kit's "Examples". */
  label?: string;
}

interface PageFrameCommonProps<Id extends string> {
  /** The page heading: the same title the navigation shows for the page. */
  title: ReactNode;
  /** One line under the heading. */
  description?: ReactNode;
  /** Controls beside the heading, such as a boundary picker; kept when the host shows the title. */
  actions?: ReactNode;
  /**
   * Named examples, offered in a picker at the start of the actions (framed, the start of the
   * header bar). Unset, no picker. Labels come from the page's catalog.
   */
  examples?: ToolExamples<Id>;
  /**
   * Whether the host already shows the page title, so the frame omits its own title row (the
   * heading and description) and keeps tabs and actions. Unset, it follows the embedded
   * presentation hint: a document opened with `embedded=1` runs inside a host that titles it.
   */
  hostTitle?: boolean;
  /**
   * A loading or error state shown in place of the page body (tabs and content). The heading
   * and actions stay, so the page never loses its title while it waits or fails.
   */
  status?: ReactNode;
  /** The query string the selected tab lives in. Unset, the document's own (`useLocationSearch`). */
  search?: SearchParamsAdapter;
  /** How selecting a tab enters history: `replace` (the default) or `push`. */
  tabHistory?: HistoryMode;
  /** Accessible name of the tab list. Unset, the title when it is a string. */
  tabsLabel?: string;
}

/** A page with one feature: its content directly, never a tab bar. */
export interface SingleFeaturePageProps<Id extends string = string>
  extends PageFrameCommonProps<Id> {
  children: ReactNode;
  sections?: never;
}

/**
 * A page with sub-features. Two or more sections show a tab bar and the selected section; one
 * section renders directly with no tab bar. Page code opens a section with `useOpenSection`.
 */
export interface SectionedPageProps<Id extends string = string> extends PageFrameCommonProps<Id> {
  sections: readonly PageSection[];
  children?: never;
}

export type PageFrameProps<Id extends string = string> =
  | SingleFeaturePageProps<Id>
  | SectionedPageProps<Id>;
