import { boundaryIcon, groupIcon, sectionIcon } from './navigation-icons';
import type { MenuGroup, MenuItem, NavGroup, NavItem } from './types';

/**
 * The menu as the shells show it: menu group → item. Every boundary's items join the catalog
 * group they declare, so "Learn" appears once however many boundaries contribute to it.
 * Groups follow `groupOrder`, then any other group in first-seen order; items within a group
 * follow their `order`, boundaries in served order among equal orders. An item from a source
 * that names no group joins its section label's group, and a boundary's unsectioned items form
 * a group under the boundary's own label. A boundary label is attached as a badge only to items
 * whose title another item of the same group shares.
 */
export function menuGroups(
  groups: readonly NavGroup[],
  groupOrder: readonly string[] = [],
): MenuGroup[] {
  const menus = new Map<string, MenuGroup>();
  // A section label some item pairs with a catalog group stands for that group.
  const sectionGroups = new Map<string, string>();
  for (const item of groups.flatMap((group) => group.items)) {
    const declared = item.group?.trim();
    const section = item.section?.trim();
    if (declared && section && !sectionGroups.has(section)) sectionGroups.set(section, declared);
  }
  for (const group of groups) {
    for (const item of group.items) {
      const section = item.section?.trim();
      const declared = item.group?.trim() || (section && sectionGroups.get(section));
      const id = declared || (section ? `section:${section}` : `${group.boundary}:`);
      let menu = menus.get(id);
      if (!menu) {
        menu = {
          id,
          title: section || group.label,
          icon: declared
            ? groupIcon(declared)
            : section
              ? sectionIcon(section)
              : boundaryIcon(group),
          boundaryLabels: [],
          items: [],
        };
        menus.set(id, menu);
      }
      if (!menu.boundaryLabels.includes(group.label)) menu.boundaryLabels.push(group.label);
      menu.items.push({ ...item, boundary: item.boundary ?? group.boundary });
    }
  }
  const labels = new Map(groups.map((group) => [group.boundary, group.label]));
  const rank = (id: string) => {
    const index = groupOrder.indexOf(id);
    return index === -1 ? groupOrder.length : index;
  };
  return [...menus.values()]
    .map((menu, seen) => ({ menu, seen }))
    .sort((a, b) => rank(a.menu.id) - rank(b.menu.id) || a.seen - b.seen)
    .map(({ menu }) => ({ ...menu, items: withBadges(sortByOrder(menu.items), labels) }));
}

/** The item a route names: on its boundary when that boundary lists it, else its first entry. */
export function activeMenuItem(
  menus: readonly MenuGroup[],
  activeId: string | null,
  activeBoundary?: string,
): MenuItem | undefined {
  if (!activeId) return undefined;
  const items = menus.flatMap((menu) => flatten(menu.items));
  const matches = items.filter((item) => item.id === activeId);
  return matches.find((item) => item.boundary === activeBoundary) ?? matches[0];
}

function flatten(items: readonly MenuItem[]): MenuItem[] {
  return items.flatMap((item) => [
    item,
    ...flatten((item.children ?? []).map((child) => asMenuItem(child, item.boundary))),
  ]);
}

/** A child entry belongs to its parent's boundary unless it names its own. */
export function asMenuItem(item: NavItem, boundary: string): MenuItem {
  return { ...item, boundary: item.boundary ?? boundary };
}

function sortByOrder(items: MenuItem[]): MenuItem[] {
  const last = Number.MAX_SAFE_INTEGER;
  return items
    .map((item, index) => ({ item, index }))
    .sort((a, b) => (a.item.order ?? last) - (b.item.order ?? last) || a.index - b.index)
    .map(({ item }) => item);
}

function withBadges(items: MenuItem[], labels: Map<string, string>): MenuItem[] {
  return items.map((item) => {
    const shared = items.some(
      (other) => other !== item && other.menu === item.menu && other.boundary !== item.boundary,
    );
    return shared ? { ...item, badge: labels.get(item.boundary) ?? item.boundary } : item;
  });
}
