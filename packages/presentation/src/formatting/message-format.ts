// Fills a catalog template with its parameters: the grammar `lwy-i18n` validates (libs/design,
// `text.rs` and `plural.rs`). `{name}` takes a parameter; `{{` and `}}` are literal braces; and
// `{count, plural, one {# file} other {# files}}` picks the branch for the count's plural category
// in the locale (`Intl.PluralRules`), falling back to `other`, with `#` as the formatted count.
// Inside a plural block braces are structural, never escapes.
import type { Locale } from '#presentation/types';

/** Placeholder values; numbers are formatted for the locale. */
export type TranslationParameters = Readonly<Record<string, string | number>>;

const pluralRules = new Map<Locale, Intl.PluralRules>();

function pluralCategory(locale: Locale, count: number): string {
  let rules = pluralRules.get(locale);
  if (rules === undefined) {
    rules = new Intl.PluralRules(locale);
    pluralRules.set(locale, rules);
  }
  return rules.select(count);
}

type Show = (value: string | number) => string;

function parameter(
  parameters: TranslationParameters | undefined,
  name: string,
): string | number | undefined {
  if (!parameters || !Object.prototype.hasOwnProperty.call(parameters, name)) return undefined;
  return parameters[name];
}

const HEADER = /\{(\w+)\s*,\s*plural\s*,/y;
const CATEGORY = /\s*([a-z]+)\s*\{/y;
const PLACEHOLDER = /\{(\w+)\}/y;

interface Block {
  name: string;
  forms: Map<string, string>;
  end: number;
}

/** The plural block at `start`, or `null` when the text there is not one. */
function readBlock(template: string, start: number): Block | null {
  HEADER.lastIndex = start;
  const header = HEADER.exec(template);
  if (!header) return null;
  const forms = new Map<string, string>();
  let at = HEADER.lastIndex;
  for (;;) {
    while (/\s/.test(template[at] ?? '')) at += 1;
    if (template[at] === '}') return { name: header[1], forms, end: at + 1 };
    CATEGORY.lastIndex = at;
    const category = CATEGORY.exec(template);
    if (!category) return null;
    let depth = 0;
    let close = CATEGORY.lastIndex;
    for (; close < template.length; close += 1) {
      const char = template[close];
      if (char === '{') depth += 1;
      else if (char === '}' && depth === 0) break;
      else if (char === '}') depth -= 1;
    }
    if (close >= template.length) return null;
    forms.set(category[1], template.slice(CATEGORY.lastIndex, close));
    at = close + 1;
  }
}

/** One branch: `#` is the count and `{name}` a parameter. */
function fillBranch(
  branch: string,
  count: string | number | undefined,
  parameters: TranslationParameters | undefined,
  show: Show,
): string {
  return branch.replace(/#|\{(\w+)\}/g, (token, name: string | undefined) => {
    const value = name === undefined ? count : parameter(parameters, name);
    return value === undefined ? token : show(value);
  });
}

/**
 * `template` with its parameters filled in for `locale`. `show` renders one value (numbers
 * formatted for the locale). An unknown name, or a block that does not parse, stays as written.
 */
export function formatMessage(
  locale: Locale,
  template: string,
  parameters: TranslationParameters | undefined,
  show: Show,
): string {
  let out = '';
  let at = 0;
  while (at < template.length) {
    const char = template[at];
    const next = template[at + 1];
    if ((char === '{' && next === '{') || (char === '}' && next === '}')) {
      out += char;
      at += 2;
      continue;
    }
    if (char !== '{') {
      out += char;
      at += 1;
      continue;
    }
    const block = readBlock(template, at);
    if (block) {
      const count = parameter(parameters, block.name);
      const category = typeof count === 'number' ? pluralCategory(locale, count) : 'other';
      const branch = block.forms.get(category) ?? block.forms.get('other') ?? '';
      out += fillBranch(branch, count, parameters, show);
      at = block.end;
      continue;
    }
    PLACEHOLDER.lastIndex = at;
    const placeholder = PLACEHOLDER.exec(template);
    if (placeholder) {
      const value = parameter(parameters, placeholder[1]);
      out += value === undefined ? placeholder[0] : show(value);
      at = PLACEHOLDER.lastIndex;
      continue;
    }
    out += char;
    at += 1;
  }
  return out;
}
