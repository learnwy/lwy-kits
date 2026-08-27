// BoundaryPicker — a labeled boundary dropdown for the console's boundary-scoped pages
// (Skills&Rules / Models&Keys / Req). Wraps @lwy/ui Select (no third-party). Hidden when only one
// boundary is mounted (nothing to switch). Pair with useBoundaries() + useLocalStorageValue for a
// persisted selection.
import { Select } from '../form';
import type { BoundaryPickerProps } from './types';

export function BoundaryPicker({ boundaries, value, onChange }: BoundaryPickerProps) {
  if (boundaries.length <= 1) return null;
  return (
    <div className="mb-4 flex items-center gap-2">
      <span className="text-[12px] font-medium uppercase tracking-wide text-fg-dim">Boundary</span>
      <Select
        ariaLabel="boundary"
        value={value}
        onChange={onChange}
        options={boundaries.map((b) => ({ value: b.boundary, label: `${b.boundary} · ${b.edition}` }))}
      />
    </div>
  );
}
