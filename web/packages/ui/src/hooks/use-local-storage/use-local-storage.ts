import { useCallback, useContext, useEffect, useRef, useState } from 'react';
import { PageStoreContext } from './page-store';
import { browserStorage, type StorageKey } from './storage-keys';
import { readStorageValue, type StorageValidator, storedValue } from './storage-value';

interface Slot<T> {
  key: StorageKey;
  value: T;
  /** The stored value has been read (always, for `localStorage`; after `store.get` for a host). */
  loaded: boolean;
  /** The value was set by the page since it was read, so it is written back. */
  dirty: boolean;
}

/**
 * A value kept under `key`, a key from the app's registry (`defineStorageKeys`). A stored value
 * that fails `validate` (or, without one, does not match the type of `initial`) reads as
 * `initial`.
 *
 * A page keeps it in `localStorage`. Under a `PageStoreContext` store (a framed extension page,
 * whose `HostStoreProvider` supplies its host's per-extension store, since the web app's
 * sandboxed frame has no `localStorage`) it is kept there under the same key: the value is
 * `initial` until the store answers, and is written back
 * only once the page sets it. The third element says whether the stored value has been read
 * (always true for `localStorage`): a page that derives or prunes data from the stored value
 * waits for it, so it never acts on `initial` and then loses what the host held.
 */
export function useLocalStorageValue<T>(
  key: StorageKey,
  initial: T,
  validate?: StorageValidator<T>,
): [T, (v: T | ((p: T) => T)) => void, boolean] {
  // The provider fixes it for the document's lifetime (`HostStoreProvider` reads it once).
  const store = useContext(PageStoreContext);
  const read = (k: StorageKey): Slot<T> =>
    store
      ? { key: k, value: initial, loaded: false, dirty: false }
      : {
          key: k,
          value: readStorageValue(browserStorage(), k, initial, validate),
          loaded: true,
          dirty: false,
        };
  const [state, setState] = useState(() => read(key));
  // A scope change reads its own value before rendering children or persisting anything.
  if (state.key !== key) setState(read(key));
  // The host read resolves later; it must use the values of the render that asked for it.
  const latest = useRef({ initial, validate });
  latest.current = { initial, validate };
  useEffect(() => {
    if (!store) return;
    let live = true;
    const settle = (value: (slot: Slot<T>) => T) =>
      setState((slot) =>
        !live || slot.key !== key || slot.loaded
          ? slot
          : { ...slot, loaded: true, value: slot.dirty ? slot.value : value(slot) },
      );
    store.get(key).then(
      (stored) =>
        settle((slot) =>
          stored === undefined
            ? slot.value
            : storedValue(stored, latest.current.initial, latest.current.validate),
        ),
      () => settle((slot) => slot.value),
    );
    return () => {
      live = false;
    };
  }, [key, store]);
  useEffect(() => {
    // Only a value the page set is written: reading must never replace what is stored (a stored
    // value that does not parse would otherwise be overwritten by `initial` on mount).
    if (state.key !== key || !state.dirty) return;
    if (store) {
      store.set(key, state.value).catch(() => undefined);
      return;
    }
    try {
      browserStorage()?.setItem(key, JSON.stringify(state.value));
    } catch {
      /* Storage may be blocked. */
    }
  }, [key, state, store]);
  const set = useCallback(
    (value: T | ((previous: T) => T)) => {
      setState((previous) => {
        const current =
          previous.key === key
            ? previous
            : store
              ? { key, value: initial, loaded: false, dirty: false }
              : {
                  key,
                  value: readStorageValue(browserStorage(), key, initial, validate),
                  loaded: true,
                  dirty: false,
                };
        return {
          ...current,
          dirty: true,
          value: typeof value === 'function' ? (value as (p: T) => T)(current.value) : value,
        };
      });
    },
    [key, initial, validate, store],
  );
  return [state.value, set, state.key === key && state.loaded];
}
