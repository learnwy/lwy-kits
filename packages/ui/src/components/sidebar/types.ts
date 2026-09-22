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
