// Display labels for the preference choices every lwy surface offers. The text lives in
// `preference-labels.strings.json`; `make i18n` generates `preference-labels.strings.ts` from it.
import { preferenceLabels, preferenceLabelsById } from './preference-labels.strings';
import { translate } from './translate';
import type { Locale, Preferences } from './types';

/** The preferences whose choices have a label. */
export type LabeledPreference = 'mode' | 'language';

type LabelId = { [K in LabeledPreference]: `${K}.${Preferences[K]}` }[LabeledPreference];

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
