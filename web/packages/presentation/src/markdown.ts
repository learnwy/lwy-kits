// Framework-free markdown rendering: GitHub-flavoured markdown parsed by `marked`, then sanitized
// by DOMPurify under a policy the caller passes in. The output is HTML that is safe to assign to
// `innerHTML`. Rendering needs a browser DOM: without one it throws rather than return
// unsanitized HTML.
import DOMPurify, { type Config } from 'dompurify';
import { marked } from 'marked';

/**
 * What survives sanitization. Either DOMPurify's HTML profile (no allow-lists), or an explicit
 * tag allow-list with an optional attribute allow-list. An attribute allow-list needs a tag
 * allow-list: DOMPurify's profile replaces any attribute list. Active content is removed whatever
 * the policy says.
 */
export type MarkdownPolicy = {
  /** Tags removed in addition to the always-forbidden ones. */
  readonly forbidTags?: readonly string[];
} & (
  | { readonly allowedTags?: undefined; readonly allowedAttributes?: undefined }
  | {
      /** Only these tags are kept. */
      readonly allowedTags: readonly string[];
      /** When set, only these attributes are kept (event handlers never are). */
      readonly allowedAttributes?: readonly string[];
    }
);

/**
 * Tags no policy can admit: scripts, styles, embedded documents or plugins, and document-level
 * tags that redirect links or load resources.
 */
export const ALWAYS_FORBIDDEN_TAGS: readonly string[] = [
  'script',
  'style',
  'iframe',
  'object',
  'embed',
  'base',
  'link',
  'meta',
];

const isEventHandler = (name: string) => /^on/i.test(name);

/** The DOMPurify configuration a policy maps to (exported for tests and diagnostics). */
export function sanitizerConfig(policy: MarkdownPolicy = {}): Config {
  if (policy.allowedAttributes && !policy.allowedTags) {
    throw new Error(
      'allowedAttributes needs allowedTags: the HTML profile replaces attribute lists',
    );
  }
  const forbidden = new Set(
    [...ALWAYS_FORBIDDEN_TAGS, ...(policy.forbidTags ?? [])].map((tag) => tag.toLowerCase()),
  );
  const config: Config = { FORBID_TAGS: [...forbidden] };
  if (policy.allowedTags) {
    config.ALLOWED_TAGS = policy.allowedTags.filter((tag) => !forbidden.has(tag.toLowerCase()));
    if (policy.allowedAttributes) {
      config.ALLOWED_ATTR = policy.allowedAttributes.filter((name) => !isEventHandler(name));
    }
  } else {
    config.USE_PROFILES = { html: true };
  }
  return config;
}

/** How the rendered HTML is shaped beyond sanitizing. */
export interface MarkdownOptions {
  /**
   * Gives each heading without an id a GitHub-style slug id (`## Getting started` →
   * `getting-started`; a repeat gets `-1`, `-2`, …), so in-document links (`[x](#getting-started)`)
   * reach it. The ids are added after sanitizing, so a policy's attribute list does not drop them.
   */
  readonly headingIds?: boolean;
}

/**
 * The GitHub-style anchor slug of a heading's text: lower case, punctuation and symbols dropped
 * (letters, marks, digits, `-`, and `_` stay, in any script), and each space a hyphen.
 */
export function headingSlug(text: string): string {
  return text
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{M}\p{N}\p{Pc}\- ]/gu, '')
    .replace(/ /g, '-');
}

/**
 * A slugger for one document, as GitHub's: each call returns the heading's slug, or the slug with
 * the first free `-1`, `-2`, … suffix when that id is taken (also by an earlier suffixed one, so
 * "A", "A", "A 1" become `a`, `a-1`, `a-1-1`). An empty slug stays empty.
 */
export function headingSlugger(): (text: string) => string {
  const taken = new Set<string>();
  return (text) => {
    const slug = headingSlug(text);
    if (slug === '') return slug;
    let id = slug;
    for (let n = 1; taken.has(id); n += 1) id = `${slug}-${n}`;
    taken.add(id);
    return id;
  };
}

function withHeadingIds(html: string): string {
  // `window.document`: the window DOMPurify sanitized with, also where only `window` is global.
  const template = window.document.createElement('template');
  template.innerHTML = html;
  const slug = headingSlugger();
  for (const heading of template.content.querySelectorAll('h1, h2, h3, h4, h5, h6')) {
    if (heading.id) continue;
    const id = slug(heading.textContent ?? '');
    if (id !== '') heading.id = id;
  }
  return template.innerHTML;
}

/** Parse GitHub-flavoured markdown and sanitize it under `policy`. */
export function renderMarkdown(
  source: string,
  policy: MarkdownPolicy = {},
  options: MarkdownOptions = {},
): string {
  if (!DOMPurify.isSupported) {
    throw new Error('renderMarkdown needs a browser DOM to sanitize its output');
  }
  const html = marked.parse(source, { gfm: true, async: false }) as string;
  const clean = DOMPurify.sanitize(html, {
    ...sanitizerConfig(policy),
    RETURN_TRUSTED_TYPE: false,
  });
  return options.headingIds ? withHeadingIds(clean) : clean;
}
