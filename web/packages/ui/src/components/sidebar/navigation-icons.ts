import { Icons, type IconName } from '#ui/components/icon';

/** Boundary identity and edition are stable even when its display label changes. */
export function boundaryIcon(source: { boundary: string; edition: string }): IconName {
  if (source.boundary === 'base') return Icons.Command;
  if (source.edition === 'personal') return Icons.Star;
  if (source.edition === 'internal') return Icons.Reports;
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
    case 'review':
      return Icons.Check;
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
