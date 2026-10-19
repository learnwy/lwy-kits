import { Icons, type IconName } from '#ui/components/icon';
import type { NavGroup } from './types';

/** Boundary identity and edition are stable even when its display label changes. */
export function boundaryIcon(group: Pick<NavGroup, 'boundary' | 'edition'>): IconName {
  if (group.boundary === 'base') return Icons.Command;
  if (group.edition === 'personal') return Icons.Star;
  if (group.edition === 'internal') return Icons.Reports;
  return Icons.Feature;
}

/** A catalog group's icon by its id, which no translation changes. */
export function groupIcon(id: string): IconName {
  switch (id) {
    case 'dashboard':
      return Icons.Overview;
    case 'manage':
      return Icons.Settings;
    case 'learn':
      return Icons.Entities;
    case 'work':
      return Icons.Reports;
    case 'runtime':
      return Icons.Events;
    case 'tools':
      return Icons.Utilities;
    case 'design':
      return Icons.Color;
    case 'productivity':
      return Icons.Clock;
    case 'life':
      return Icons.Sun;
    case 'research':
      return Icons.Search;
    default:
      return Icons.Feature;
  }
}

/** Section titles come from navigation metadata; labels may be translated for display. */
export function sectionIcon(title: string): IconName {
  return groupIcon(title.toLowerCase());
}
