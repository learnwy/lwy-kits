// The boundary a page shows, chosen from the daemon's list: a stored choice only while it is still
// a listed boundary of the wanted edition, else the page's preferred one, else the first listed.
import type { BoundaryRef } from './types';

export interface BoundaryChoiceOptions {
  /** Only boundaries of this edition (or these editions) can be chosen, e.g. `internal`. */
  edition?: string | readonly string[];
  /** Chosen when nothing valid is stored, if it is a candidate (e.g. the route's boundary). */
  preferred?: string;
}

/** The boundaries `options.edition` admits, in list order. */
export function boundaryCandidates(
  boundaries: readonly BoundaryRef[],
  edition: BoundaryChoiceOptions['edition'],
): BoundaryRef[] {
  if (edition === undefined) return [...boundaries];
  const editions: readonly string[] = typeof edition === 'string' ? [edition] : edition;
  return boundaries.filter((item) => editions.includes(item.edition));
}

/**
 * The boundary to show: `stored` when it is a candidate, else `preferred` when it is one, else
 * the first candidate; `null` when no listed boundary is a candidate.
 */
export function chooseBoundary(
  boundaries: readonly BoundaryRef[],
  stored: string | null,
  { edition, preferred }: BoundaryChoiceOptions = {},
): string | null {
  const candidates = boundaryCandidates(boundaries, edition);
  const listed = (id: string | null | undefined) =>
    id != null && candidates.some((item) => item.boundary === id);
  if (listed(stored)) return stored;
  if (listed(preferred)) return preferred ?? null;
  return candidates[0]?.boundary ?? null;
}
