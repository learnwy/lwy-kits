// Joins a list of words into one phrase for a locale ("a, b, and c" in English, the enumeration
// comma and the conjunction in Chinese): the one owner of a list inside a sentence, so no page
// writes `.join(', ')` into prose. A join that is data (CSV, a path, code) is not a sentence and
// keeps its own separator.
import type { Locale } from '#presentation/types';

/** `conjunction` "a, b, and c"; `disjunction` "a, b, or c"; `unit` "3 ft, 7 in" (no "and"). */
export type ListType = 'conjunction' | 'disjunction' | 'unit';

export interface ListFormatOptions {
  /** Default `conjunction`. */
  type?: ListType;
  /** Default `long`; `narrow` drops the connective where the locale allows ("a, b, c"). */
  style?: 'long' | 'short' | 'narrow';
}

interface ListFormatter {
  format(items: Iterable<string>): string;
}

// `Intl.ListFormat` is ES2021; the shared tsconfig's lib is ES2020, though every engine the kit
// supports (and Node 22) has it, so the constructor is typed here rather than widening the lib.
const ListFormat = (
  Intl as unknown as {
    ListFormat: new (locale: string, options: Required<ListFormatOptions>) => ListFormatter;
  }
).ListFormat;

const formatters = new Map<string, ListFormatter>();

/** `items` as one phrase for `locale`: `formatList(['a', 'b', 'c'], 'en')` → "a, b, and c". */
export function formatList(
  items: readonly string[],
  locale: Locale,
  { type = 'conjunction', style = 'long' }: ListFormatOptions = {},
): string {
  const key = `${locale}|${type}|${style}`;
  let formatter = formatters.get(key);
  if (formatter === undefined) {
    formatter = new ListFormat(locale, { type, style });
    formatters.set(key, formatter);
  }
  return formatter.format(items);
}
