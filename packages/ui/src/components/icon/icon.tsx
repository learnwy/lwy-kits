// Callers use the semantic Icons map from this module; the drawings are our own. The svg names
// its icon in `data-lwy-icon`, namespaced so a page's own `data-icon` markup never matches it.
// Both tables are generated from libs/design's design/icons.json (`pnpm run generate`).
import { ICON_GLYPHS } from './glyphs';
import { resolveIcon } from './icons';
import type { IconProps } from './types';

export function Icon({ name, size = 16, className, strokeWidth = 2 }: IconProps) {
  const icon = ICON_GLYPHS[name] ? name : resolveIcon(name);
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
      data-lwy-icon={icon}
      aria-hidden="true"
      focusable="false"
    >
      {ICON_GLYPHS[icon].map((d) => (
        <path key={d} d={d} />
      ))}
    </svg>
  );
}
