import type { ReactNode } from 'react';
import type { IconName } from '#ui/components/icon';

export interface NavItem {
  id: string;
  menu: string;
  path: string;
  section?: string;
  /**
   * The catalog group the item belongs to (`manage`, `tools`, …). Items of every boundary that
   * name the same group share one menu group; `section` is that group's label.
   */
  group?: string;
  /** Position within the menu group; items of several boundaries merge by it. */
  order?: number;
  proxied?: boolean;
  boundary?: string;
  icon?: IconName;
  /** Title per language tag for an extension item; `menu` is the wire-language title. */
  titles?: Record<string, string>;
  /** The extension (package) that declared this item; set for hosted items only. */
  extension?: string;
  children?: NavItem[];
}

export interface NavGroup {
  boundary: string;
  edition: string;
  label: string;
  items: NavItem[];
}

/** An item placed in a menu group, with the boundary that declared it. */
export interface MenuItem extends NavItem {
  boundary: string;
  /**
   * The declaring boundary's label, set only where it disambiguates: another item of the same
   * menu group carries the same title.
   */
  badge?: string;
}

/** One menu group: the catalog group (or a boundary's own unsectioned items) and its items. */
export interface MenuGroup {
  /** The catalog group id, or `<boundary>:` for a boundary's items that name no group. */
  id: string;
  title: string;
  icon: IconName;
  /** Labels of the boundaries contributing items, in boundary order. */
  boundaryLabels: string[];
  items: MenuItem[];
}

export interface SidebarProps {
  /** The navigation as served, one entry per boundary; the sidebar regroups it by menu group. */
  groups: NavGroup[];
  /** Catalog group ids in menu order; groups outside it follow in first-seen order. */
  groupOrder?: readonly string[];
  activeId: string | null;
  activeBoundary?: string;
  onSelect: (item: NavItem) => void;
  footer?: ReactNode;
  label?: (text: string) => string;
}
