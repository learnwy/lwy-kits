import type { ReactNode } from 'react';
import type { HistoryMode } from '#ui/hooks/use-location-search';
import type { PageSection, ToolExamples } from '#ui/components/page-frame';

interface ToolFrameCommonProps<Id extends string> {
  /** The heading. Unset, the surrounding `ToolPageContext`'s title. */
  title?: string;
  /** One line under the heading. Unset, the surrounding `ToolPageContext`'s description. */
  description?: string;
  /** Named examples, offered in a picker beside the on-device note. Unset, no picker. */
  examples?: ToolExamples<Id>;
}

/** A tool with one feature: its content directly. */
export interface SingleToolFrameProps<Id extends string = string> extends ToolFrameCommonProps<Id> {
  children: ReactNode;
  sections?: never;
}

/** A tool with sections, shown as tabs when there are two or more. */
export interface SectionedToolFrameProps<Id extends string = string>
  extends ToolFrameCommonProps<Id> {
  sections: readonly PageSection[];
  children?: never;
  /** Accessible name of the tab list. */
  tabsLabel?: string;
  /** How selecting a tab enters history; `replace` by default. */
  tabHistory?: HistoryMode;
}

export type ToolFrameProps<Id extends string = string> =
  | SingleToolFrameProps<Id>
  | SectionedToolFrameProps<Id>;
