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

/** What `useExamples` needs from the page. */
export interface ExamplesOptions<E extends { id: string }> {
  /** Loads the example into the page's inputs. */
  apply: (example: E) => void;
  /** The example's label in the page's language, usually `t(example.label)`. */
  label: (example: E) => string;
  /** The picker's accessible name. Unset, the kit's "Examples". */
  pickerLabel?: string;
  /** The example the inputs hold on the first render. Unset, the inputs are the reader's own. */
  initial?: E['id'];
}

/** The picker `useExamples` keeps, and the two ways a page says the reader edited. */
export interface ExampleChoice<Id extends string> {
  /** For `ToolFrame`'s or `PageFrame`'s `examples`. */
  examples: ToolExamples<Id>;
  /** Marks the inputs as the reader's own: the picker shows its prompt again. */
  edited: () => void;
  /** Wraps a setter so that every change through it also marks the inputs as the reader's own. */
  editing: <V>(set: (value: V) => void) => (value: V) => void;
}
