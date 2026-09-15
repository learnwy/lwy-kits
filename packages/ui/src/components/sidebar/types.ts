import type { ReactNode } from 'react';

export interface NavItem {
  id: string;
  menu: string;
  path: string;
  section?: string;
  proxied?: boolean;
  boundary?: string;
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
}
