import type { Menu, MenuItem } from '@learnwy/host';
import { Icons, resolveIcon } from '#ui/components/icon';
import { boundaryIcon, groupIcon } from './navigation-icons';
import type { SidebarGroup, SidebarItem, SidebarMenuOptions } from './types';

/** Language tags a manifest may carry for a shell locale, most specific first. */
const titleTags: Readonly<Record<string, readonly string[]>> = {
  'zh-CN': ['zh-CN', 'zh-Hans', 'zh'],
  en: ['en'],
};

/** An item's title for `locale`: its `titles` entry for the locale, else the wire-language `menu`. */
export function menuItemTitle(item: Pick<MenuItem, 'menu' | 'titles'>, locale = 'en'): string {
  const tags = titleTags[locale] ?? [locale];
  return tags.map((tag) => item.titles?.[tag]).find((title) => title) ?? item.menu;
}

/**
 * The served menu as a shell draws it: the groups and items exactly in the order given, each
 * titled and drawn. The daemon (`GET /api/menu`) has already grouped, ordered, and badged them,
 * so nothing here merges, sorts, or decides a badge.
 */
export function sidebarMenu(menu: Menu, options: SidebarMenuOptions = {}): SidebarGroup[] {
  const { locale, groupTitle } = options;
  return menu.groups.map((served, index) => {
    const first = served.items[0];
    return {
      key: served.group ?? `other-${index}`,
      group: served.group,
      title: (served.group && groupTitle?.(served.group)) || served.label,
      icon: served.group ? groupIcon(served.group) : first ? boundaryIcon(first) : Icons.Feature,
      items: served.items.map(
        (item): SidebarItem => ({
          item,
          href: options.itemHref?.(served.group, item),
          title: menuItemTitle(item, locale),
          icon: resolveIcon(item.icon),
        }),
      ),
    };
  });
}

/** The entry a route names: on its boundary when that boundary lists it, else its first entry. */
export function activeSidebarItem(
  groups: readonly SidebarGroup[],
  activeId: string | null,
  activeBoundary?: string,
): SidebarItem | undefined {
  if (!activeId) return undefined;
  const matches = groups
    .flatMap((group) => group.items)
    .filter((entry) => entry.item.id === activeId);
  return matches.find((entry) => entry.item.boundary === activeBoundary) ?? matches[0];
}
