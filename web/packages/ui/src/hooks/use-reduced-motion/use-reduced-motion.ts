import { useSyncExternalStore } from 'react';
import type { MotionPreference } from './types';

const REDUCED_MOTION_QUERY = '(prefers-reduced-motion: reduce)';

/** The query list, or `undefined` without a window or `matchMedia` (a server render, an old test DOM). */
function reducedMotionQuery(): MediaQueryList | undefined {
  return typeof window === 'undefined' ? undefined : window.matchMedia?.(REDUCED_MOTION_QUERY);
}

/**
 * The browser's `prefers-reduced-motion: reduce` media query, followed live. Without a window or
 * `matchMedia` it reports full motion and never changes.
 */
export const browserMotion: MotionPreference = {
  reduced: () => reducedMotionQuery()?.matches === true,
  subscribe: (onChange) => {
    const query = reducedMotionQuery();
    if (!query)
      return () => {
        /* no matchMedia listener to remove */
      };
    query.addEventListener('change', onChange);
    return () => query.removeEventListener('change', onChange);
  },
};

/**
 * Whether the reader asks for reduced motion (`browserMotion` unless the caller passes its own
 * preference), following changes while the page is open. A page skips or shortens a script-driven
 * animation when it is `true`; a CSS animation uses Tailwind's `motion-reduce:` variant instead.
 */
export function useReducedMotion(preference: MotionPreference = browserMotion): boolean {
  return useSyncExternalStore(preference.subscribe, preference.reduced, preference.reduced);
}
