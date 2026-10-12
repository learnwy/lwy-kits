import type { ReactNode } from 'react';
import type { IconName } from '../icon';

export interface NavItem {
  id: string;
  menu: string;
  path: string;
  section?: string;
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

export interface SidebarProps {
  groups: NavGroup[];
  activeId: string | null;
  activeBoundary?: string;
  onSelect: (item: NavItem) => void;
  footer?: ReactNode;
  label?: (text: string) => string;
}
