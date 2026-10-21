import type { ReactNode } from 'react';

export interface TabItem<T extends string> {
  id: T;
  label: ReactNode;
}

export interface TabsProps<T extends string> {
  /** Accessible name of the tab list. */
  label: string;
  items: readonly TabItem<T>[];
  /** The selected tab; its panel is `children`. */
  active: T;
  onSelect: (id: T) => void;
  /** The selected tab's panel. */
  children: ReactNode;
  /** Classes of the panel element (for example, to let it fill a flex column). */
  panelClassName?: string;
  /** An extra class of the tab list, for a layout that sizes the row (`PageFrame`'s). */
  listClassName?: string;
}
