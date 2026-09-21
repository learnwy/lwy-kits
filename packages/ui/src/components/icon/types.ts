import type { LucideIcon } from 'lucide-react';

export type IconName =
  | 'overview' | 'entities' | 'models' | 'tools' | 'utilities' | 'events' | 'cron' | 'req' | 'install'
  | 'canteen' | 'star' | 'chevron-right' | 'chevron-down' | 'close' | 'external' | 'search';

export interface IconProps {
  name: IconName;
  size?: number;
  className?: string;
  strokeWidth?: number;
}

export type IconMap = Record<IconName, LucideIcon>;
