// useBoundaryChoice — the one way a page chooses which boundary's data it shows. It waits for the
// daemon's list (choosing from the base-only placeholder would show the wrong boundary first and
// then jump), keeps the person's choice under the page's storage key, and ignores a stored choice
// that is no longer a listed boundary of the wanted edition.
import { useCallback } from 'react';
import { type StorageKey, useLocalStorageValue } from '#ui/hooks/use-local-storage';
import { type BoundaryChoiceOptions, boundaryCandidates, chooseBoundary } from './boundary-choice';
import type { BoundaryListStatus, BoundaryRef } from './types';
import { useBoundaryList } from './use-boundaries';

export interface BoundaryChoice {
  /** The boundary to show; `null` when the list holds no boundary of the wanted edition. */
  boundary: string | null;
  /** The boundaries that can be chosen (the edition's), for a `BoundaryPicker`. */
  boundaries: BoundaryRef[];
  /** Stores the person's choice. */
  setBoundary: (boundary: string) => void;
  /** `ready`, or `error` when the read failed and the list is the base-only fallback. */
  status: Exclude<BoundaryListStatus, 'loading'>;
}

const storedId = (value: unknown): value is string | null =>
  value === null || typeof value === 'string';

/**
 * The page's boundary choice, or `null` until the boundary list has settled. A stored choice
 * counts only while it is a listed candidate; otherwise `preferred`, then the first candidate.
 */
export function useBoundaryChoice(
  storageKey: StorageKey,
  options: BoundaryChoiceOptions = {},
): BoundaryChoice | null {
  const list = useBoundaryList();
  const [stored, store] = useLocalStorageValue<string | null>(storageKey, null, storedId);
  const setBoundary = useCallback((boundary: string) => store(boundary), [store]);
  if (list.status === 'loading') return null;
  return {
    boundary: chooseBoundary(list.boundaries, stored, options),
    boundaries: boundaryCandidates(list.boundaries, options.edition),
    setBoundary,
    status: list.status,
  };
}
