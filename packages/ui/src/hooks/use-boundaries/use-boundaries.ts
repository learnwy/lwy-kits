// useBoundaries — reads the mounted boundaries from /api/boundaries ({id, edition} for EVERY config
// boundary, incl. ones without a service like `self`). Powers the in-page BoundaryPicker so pages
// can switch which boundary's data they show. Falls back to a lone `base` boundary if unavailable.
import { useEffect, useState } from 'react';

export interface BoundaryRef {
  /** boundary id, e.g. `base` / `work` / `self`. */
  boundary: string;
  /** edition tag, e.g. `oss` / `internal` / `personal` (used for the entities API path). */
  edition: string;
}

const BASE_ONLY: BoundaryRef[] = [{ boundary: 'base', edition: 'oss' }];

export function useBoundaries(): BoundaryRef[] {
  const [list, setList] = useState<BoundaryRef[]>(BASE_ONLY);
  useEffect(() => {
    fetch('/api/boundaries')
      .then((r) => (r.ok ? r.json() : []))
      .then((rows: { id?: string; edition?: string }[]) => {
        const seen = new Set<string>();
        const out: BoundaryRef[] = [];
        for (const r of rows) {
          if (!r.id || seen.has(r.id)) continue;
          seen.add(r.id);
          out.push({ boundary: r.id, edition: r.edition || 'oss' });
        }
        setList(out.length ? out : BASE_ONLY);
      })
      .catch(() => setList(BASE_ONLY));
  }, []);
  return list;
}
