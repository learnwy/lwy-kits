import { Icons, type IconName } from '../icon';
import type { NavGroup } from './types';

/** Boundary identity and edition are stable even when its display label changes. */
export function boundaryIcon(group: Pick<NavGroup, 'boundary' | 'edition'>): IconName {
  if (group.boundary === 'base') return Icons.Command;
  if (group.edition === 'personal') return Icons.Star;
  if (group.edition === 'internal') return Icons.Reports;
  return Icons.Feature;
}

/** Section titles come from navigation metadata; labels may be translated for display. */
export function sectionIcon(title: string): IconName {
  switch (title) {
    case 'Manage':
      return Icons.Settings;
    case 'Learn':
      return Icons.Entities;
    case 'Work':
      return Icons.Reports;
    case 'Runtime':
      return Icons.Events;
    case 'Tools':
      return Icons.Utilities;
    default:
      return Icons.Feature;
  }
}
