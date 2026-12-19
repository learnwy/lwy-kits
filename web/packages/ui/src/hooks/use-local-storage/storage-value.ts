export type StorageValidator<T> = (value: unknown) => value is T;

/** Persistent values are external input; complex consumers supply their own schema. */
export function readStorageValue<T>(
  storage: Pick<Storage, 'getItem'> | undefined,
  key: string,
  initial: T,
  validate?: StorageValidator<T>,
): T {
  try {
    const raw = storage?.getItem(key);
    if (raw == null) return initial;
    return storedValue(JSON.parse(raw), initial, validate);
  } catch {
    return initial;
  }
}

/** A parsed stored value, or `initial` when it fails `validate` (or does not match its type). */
export function storedValue<T>(value: unknown, initial: T, validate?: StorageValidator<T>): T {
  const valid = validate
    ? validate(value)
    : initial === null
      ? value === null
      : Array.isArray(initial)
        ? Array.isArray(value)
        : typeof value === typeof initial &&
          (typeof value !== 'number' || Number.isFinite(value)) &&
          value !== null;
  return valid ? (value as T) : initial;
}

/**
 * The validator for a store the page reads leniently itself (a versioned or migrated shape):
 * every parsed value reaches the page's reader, which alone decides what it can use.
 */
export function anyStoredValue(_value: unknown): _value is unknown {
  return true;
}

export function stringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === 'string');
}
