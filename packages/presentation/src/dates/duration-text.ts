// A written duration in the reader's language ("43 min 12 s" in English): the one owner of
// the unit wording, so no page keeps its own `{value} min` catalog entries. The parts come from
// `durationParts`; the wording lives in `duration-text.strings.json`.
import { type DurationPart, type DurationUnit, durationParts } from './durations';
import { durationUnits, durationUnitsById } from './duration-text.strings';
import { formatList } from '#presentation/formatting/list-format';
import { translate } from '#presentation/translate';
import type { Locale } from '#presentation/types';

// Every unit has wording: a unit without a catalog entry fails type-checking here.
const unitIds: Readonly<Record<`unit.${DurationUnit}`, keyof typeof durationUnits>> =
  durationUnitsById;

/** One part in `locale`, such as `43 min` (the value formatted for the locale: `1,500 ms`). */
export function durationPartText(locale: Locale, { unit, value }: DurationPart): string {
  return translate(locale, durationUnits, unitIds[`unit.${unit}`], { value });
}

/** Parts as one phrase in `locale`, joined the way the locale lists units ("1 h 2 min"). */
export function durationPartsText(locale: Locale, parts: readonly DurationPart[]): string {
  return formatList(
    parts.map((part) => durationPartText(locale, part)),
    locale,
    { type: 'unit', style: 'narrow' },
  );
}

/**
 * A duration in seconds as words in `locale`, with the precision `durationParts` picks
 * ("43 min 12 s", "864 ms", "0 s"). `undefined` for a negative or non-finite duration (one that
 * never ends), which the page words itself ("never").
 */
export function durationText(locale: Locale, seconds: number): string | undefined {
  const parts = durationParts(seconds);
  return parts.length === 0 ? undefined : durationPartsText(locale, parts);
}
