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
    const value: unknown = JSON.parse(raw);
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
  } catch {
    return initial;
  }
}

export function stringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === 'string');
}
