// useLocalStorageValue — persisted state (like useState but backed by localStorage), with a safe
// fallback when storage is blocked (private mode / disabled). Returns [value, setValue].
// `useLocalStorage` is kept as an alias for back-compat.
import { useCallback, useEffect, useState } from 'react';

export function useLocalStorageValue<T>(key: string, initial: T): [T, (v: T | ((p: T) => T)) => void] {
  const [value, setValue] = useState<T>(() => read(key, initial));

  useEffect(() => {
    try {
      window.localStorage.setItem(key, JSON.stringify(value));
    } catch {
      /* storage blocked — keep in-memory only */
    }
  }, [key, value]);

  const set = useCallback((v: T | ((p: T) => T)) => {
    setValue((prev) => (typeof v === 'function' ? (v as (p: T) => T)(prev) : v));
  }, []);

  return [value, set];
}

/** Back-compat alias for {@link useLocalStorageValue}. */
export const useLocalStorage = useLocalStorageValue;

function read<T>(key: string, initial: T): T {
  try {
    const raw = window.localStorage.getItem(key);
    return raw == null ? initial : (JSON.parse(raw) as T);
  } catch {
    return initial;
  }
}

