// Short ids for the rows a page keeps (`h3`, `s12`): a prefix and a number no row has yet.

/** How `nextFreeIndex` and `nextFreeId` search. */
export interface FreeIdOptions {
  /** The first number tried (default: one more than the number of ids in `taken`). */
  from?: number;
}

/**
 * The first `n`, from `options.from` or one more than the number of ids in `taken`, for which
 * `<prefix><n>` is not among `taken`: with `h1` and `h3` taken, 3 is tried first and 4 returned.
 */
export function nextFreeIndex(
  prefix: string,
  taken: Iterable<string>,
  options: FreeIdOptions = {},
): number {
  const list = Array.from(taken);
  const ids = new Set(list);
  let n = options.from ?? list.length + 1;
  while (ids.has(`${prefix}${n}`)) n += 1;
  return n;
}

/** `<prefix><n>` for the `n` `nextFreeIndex` finds: an id none of `taken` has. */
export function nextFreeId(
  prefix: string,
  taken: Iterable<string>,
  options: FreeIdOptions = {},
): string {
  return `${prefix}${nextFreeIndex(prefix, taken, options)}`;
}
