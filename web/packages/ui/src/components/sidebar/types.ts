import type { ReactNode } from 'react';
import type { Menu, MenuItem, NavGroup } from '@learnwy/host';
import type { IconName } from '#ui/components/icon';

/**
 * One entry as a shell draws it: the served menu item, unchanged, with its title in the reader's
 * language and its drawable icon.
 */
export interface SidebarItem {
  /** The item as served; selecting the entry hands this back. */
  item: MenuItem;
  /** Shell navigation destination, when available. */
  href?: string;
  title: string;
  icon: IconName;
}

/** One menu group as a shell draws it, its items in the served order. */
export interface SidebarGroup {
  /** A key stable for one served menu: the catalog group, else the group's position. */
  key: string;
  /** The catalog group; absent for a boundary's items that name no known group. */
  group?: NavGroup;
  title: string;
  icon: IconName;
  items: SidebarItem[];
}

/** How a shell titles what the daemon serves. */
export interface SidebarMenuOptions {
  /** Resolve a shell link for an item. An omitted destination keeps the selection button. */
  itemHref?: (group: NavGroup | undefined, item: MenuItem) => string | undefined;
  /** The reader's locale (`en`, `zh-CN`); picks each item's title from its `titles`. */
  locale?: string;
  /**
   * A catalog group's title from the shell's own catalog (`group.<id>`); the served `label` is
   * used when this is absent or returns nothing.
   */
  groupTitle?: (group: NavGroup) => string | undefined;
}

export interface SidebarProps extends SidebarMenuOptions {
  /** The menu as the daemon serves it (`GET /api/menu`): drawn in the order given, never sorted. */
  menu: Menu;
  activeId: string | null;
  activeBoundary?: string;
  onSelect: (item: MenuItem) => void;
  footer?: ReactNode;
  label?: (text: string) => string;
}
