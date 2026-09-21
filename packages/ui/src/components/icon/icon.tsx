// Icon — the ONLY place lucide-react is imported. Pages use <Icon name="..." />, never lucide
// directly (wrapping rule). Add names in types.ts + the map here.
import {
  LayoutDashboard, BookOpen, Boxes, Blocks, Activity, Clock, GitBranch, Download,
  UtensilsCrossed, Star, ChevronRight, ChevronDown, X, ExternalLink, Search, Wrench,
} from 'lucide-react';
import type { IconMap, IconProps } from './types';

const ICONS: IconMap = {
  overview: LayoutDashboard,
  entities: BookOpen,
  models: Boxes,
  tools: Blocks,
  utilities: Wrench,
  events: Activity,
  cron: Clock,
  req: GitBranch,
  install: Download,
  canteen: UtensilsCrossed,
  star: Star,
  'chevron-right': ChevronRight,
  'chevron-down': ChevronDown,
  close: X,
  external: ExternalLink,
  search: Search,
};

export function Icon({ name, size = 16, className, strokeWidth = 2 }: IconProps) {
  const Cmp = ICONS[name] ?? Search;
  return <Cmp size={size} className={className} strokeWidth={strokeWidth} aria-hidden />;
}
