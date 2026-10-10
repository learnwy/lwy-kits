// Lucide stays behind this component. Callers use the semantic Icons map from this module.
// Both tables are generated from libs/design's design/icons.json (`lwy handbook icons`).
import { resolveIcon } from './icons';
import { LUCIDE_ICONS } from './lucide-icons';
import type { IconProps } from './types';

export function Icon({ name, size = 16, className, strokeWidth = 2 }: IconProps) {
  const Cmp = LUCIDE_ICONS[name] ?? LUCIDE_ICONS[resolveIcon(name)];
  return <Cmp size={size} className={className} strokeWidth={strokeWidth} aria-hidden />;
}
