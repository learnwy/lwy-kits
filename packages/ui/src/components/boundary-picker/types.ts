import type { BoundaryRef } from '../../hooks/use-boundaries';

export interface BoundaryPickerProps {
  /** available boundaries (from `useBoundaries()`). */
  boundaries: BoundaryRef[];
  /** currently selected boundary id. */
  value: string;
  /** called with the newly selected boundary id. */
  onChange: (boundary: string) => void;
}
