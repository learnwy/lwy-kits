// useFavorites — a persisted set of ids (stall keys). Local-only per viewer; the canteen
// backend also has a favorites API, but this hook covers the client-side ordering + toggle.
// Scope the storage key per feature so console/canteen don't collide.
import { useCallback } from 'react';
import { useLocalStorage } from '../use-local-storage';

export function useFavorites(scope: string) {
  const [ids, setIds] = useLocalStorage<string[]>(`lwy-fav-${scope}`, []);
  const set = new Set(ids);

  const isFavorite = useCallback((id: string) => set.has(id), [ids]); // eslint-disable-line react-hooks/exhaustive-deps

  const toggle = useCallback((id: string) => {
    setIds((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  }, [setIds]);

  return { ids, isFavorite, toggle };
}
