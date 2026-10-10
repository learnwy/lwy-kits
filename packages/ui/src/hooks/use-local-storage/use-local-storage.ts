import { useCallback, useEffect, useState } from 'react';
import { readStorageValue, type StorageValidator } from './storage-value';

function browserStorage() {
  try {
    return window.localStorage;
  } catch {
    return undefined;
  }
}

export function useLocalStorageValue<T>(
  key: string,
  initial: T,
  validate?: StorageValidator<T>,
): [T, (v: T | ((p: T) => T)) => void] {
  const [state, setState] = useState(() => ({
    key,
    value: readStorageValue(browserStorage(), key, initial, validate),
  }));
  // A scope change reads its own value before rendering children or persisting anything.
  if (state.key !== key)
    setState({ key, value: readStorageValue(browserStorage(), key, initial, validate) });
  useEffect(() => {
    if (state.key !== key) return;
    try {
      browserStorage()?.setItem(key, JSON.stringify(state.value));
    } catch {
      /* Storage may be blocked. */
    }
  }, [key, state]);
  const set = useCallback(
    (value: T | ((previous: T) => T)) => {
      setState((previous) => {
        const current =
          previous.key === key
            ? previous.value
            : readStorageValue(browserStorage(), key, initial, validate);
        return {
          key,
          value: typeof value === 'function' ? (value as (p: T) => T)(current) : value,
        };
      });
    },
    [key, initial, validate],
  );
  return [state.value, set];
}

export const useLocalStorage = useLocalStorageValue;
