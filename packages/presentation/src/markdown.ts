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

/** Parse GitHub-flavoured markdown and sanitize it under `policy`. */
export function renderMarkdown(source: string, policy: MarkdownPolicy = {}): string {
  if (!DOMPurify.isSupported) {
    throw new Error('renderMarkdown needs a browser DOM to sanitize its output');
  }
  const html = marked.parse(source, { gfm: true, async: false }) as string;
  return DOMPurify.sanitize(html, { ...sanitizerConfig(policy), RETURN_TRUSTED_TYPE: false });
}
