import type { LucideIcon } from 'lucide-react';
import type { IconName } from './icons';
export type { IconName } from './icons';

export interface IconProps {
  name: IconName;
  size?: number;
  className?: string;
  strokeWidth?: number;
}

export type IconMap = Record<IconName, LucideIcon>;
