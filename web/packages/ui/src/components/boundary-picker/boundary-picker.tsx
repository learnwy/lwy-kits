// BoundaryPicker — a labeled boundary dropdown for the web app's boundary-scoped pages
// (Skills&Rules / Models&Keys / Req). Wraps @learnwy/ui Select (no third-party). Hidden when only one
// boundary is mounted (nothing to switch). Pair with useBoundaries() + useLocalStorageValue for a
// persisted selection.
import { Select } from '#ui/components/form';
import { useI18n } from '#ui/hooks/use-i18n';
import { boundaryPickerMessages } from './boundary-picker.strings';
import type { BoundaryPickerProps } from './types';

export function BoundaryPicker({ boundaries, value, onChange }: BoundaryPickerProps) {
  const { t } = useI18n(boundaryPickerMessages);
  if (boundaries.length <= 1) return null;
  return (
    <div className="mb-4 flex items-center gap-2">
      <span className="text-fs-3 font-medium text-fg-dim">{t('boundaryPicker.label')}</span>
      <Select
        ariaLabel={t('boundaryPicker.label')}
        value={value}
        onChange={onChange}
        options={boundaries.map((b) => ({
          value: b.boundary,
          label: `${b.boundary} · ${b.edition}`,
        }))}
      />
    </div>
  );
}
