import { useMemo } from 'react';
import {
  type DurationPart,
  durationPartsText,
  durationPartText,
  durationText,
} from '@learnwy/presentation';
import { useLocale } from '#ui/hooks/use-i18n';

/** Duration wording in the page's locale, from `@learnwy/presentation`'s one unit catalog. */
export interface DurationWords {
  /** Seconds as words ("43 min 12 s"); `undefined` for a duration that never ends. */
  duration: (seconds: number) => string | undefined;
  /** One part ("1.23 s"), for a value already in the unit the page shows. */
  part: (part: DurationPart) => string;
  /** Parts as one phrase ("1 h 2 min"). */
  parts: (parts: readonly DurationPart[]) => string;
}

/**
 * Words durations in the page's locale, so a page never keeps its own `{value} min` catalog
 * entries: `const { duration } = useDurationText(); duration(2592)` is `43 min 12 s`.
 */
export function useDurationText(): DurationWords {
  const locale = useLocale();
  return useMemo(
    () => ({
      duration: (seconds) => durationText(locale, seconds),
      part: (part) => durationPartText(locale, part),
      parts: (parts) => durationPartsText(locale, parts),
    }),
    [locale],
  );
}
