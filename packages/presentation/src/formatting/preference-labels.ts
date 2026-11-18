// Display labels for the preference choices every lwy surface offers. The text lives in
// `preference-labels.strings.json`; `make i18n` generates `preference-labels.strings.ts` from it.
import { preferenceLabels, preferenceLabelsById } from './preference-labels.strings';
import { translate } from '#presentation/translate';
import type { Locale, Preferences } from '#presentation/types';

/**
 * The preferences whose choices all have a label. Region, time zone, and currency label only
 * `system` here (`systemChoiceLabel`); their other choices are named by `Intl.DisplayNames` or
 * are the zone id itself.
 */
export type LabeledPreference =
  | 'mode'
  | 'language'
  | 'measurement'
  | 'temperature'
  | 'hourCycle'
  | 'weekStart';

type LabelId =
  | { [K in LabeledPreference]: `${K}.${Preferences[K]}` }[LabeledPreference]
  | 'region.system'
  | 'timeZone.system'
  | 'currency.system';

// Every choice has a label: a choice without a catalog entry fails type-checking here.
const labelsById: Readonly<Record<LabelId, keyof typeof preferenceLabels>> = preferenceLabelsById;

/** The label of a preference choice in `locale`; languages are named in themselves. */
export function preferenceLabel<K extends LabeledPreference>(
  locale: Locale,
  name: K,
  value: Preferences[K],
): string {
  return translate(locale, preferenceLabels, labelsById[`${name}.${value}` as LabelId]);
}

/** The label of the `system` choice of a preference whose other choices are data. */
export function systemChoiceLabel(
  locale: Locale,
  name: 'region' | 'timeZone' | 'currency',
): string {
  return translate(locale, preferenceLabels, labelsById[`${name}.system`]);
}
