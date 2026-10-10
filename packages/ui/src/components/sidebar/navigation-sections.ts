import type { NavGroup, NavItem } from './types';

export interface NavigationSection {
  title: string;
  items: NavItem[];
}

/** Preserve the order supplied by each boundary while grouping its related pages. */
export function navigationSections(group: NavGroup): NavigationSection[] {
  const sections = new Map<string, NavItem[]>();
  for (const item of group.items) {
    const title = item.section?.trim() || group.label;
    const items = sections.get(title) ?? [];
    items.push(item);
    sections.set(title, items);
  }
  return Array.from(sections, ([title, items]) => ({ title, items }));
}
