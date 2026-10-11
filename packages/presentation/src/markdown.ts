// Framework-free markdown rendering for readers: GitHub-flavoured markdown parsed by `marked`,
// then sanitized by DOMPurify under a policy the caller passes in. The output is HTML that is safe
// to assign to `innerHTML`. Rendering needs a browser DOM: without one it throws rather than
// return unsanitized HTML.
import DOMPurify, { type Config } from 'dompurify';
import { marked } from 'marked';

/** What survives sanitization. Active content is removed whatever the policy says. */
export interface MarkdownPolicy {
  /** When set, only these tags are kept (an allow-list); otherwise DOMPurify's HTML profile. */
  readonly allowedTags?: readonly string[];
  /** When set, only these attributes are kept. */
  readonly allowedAttributes?: readonly string[];
  /** Tags removed in addition to the always-forbidden ones. */
  readonly forbidTags?: readonly string[];
}

/** Tags no policy can admit: scripts, styles, and embedded documents or plugins. */
export const ALWAYS_FORBIDDEN_TAGS: readonly string[] = [
  'script',
  'style',
  'iframe',
  'object',
  'embed',
];

/** The DOMPurify configuration a policy maps to (exported for tests and diagnostics). */
export function sanitizerConfig(policy: MarkdownPolicy = {}): Config {
  const forbidden = new Set([...ALWAYS_FORBIDDEN_TAGS, ...(policy.forbidTags ?? [])]);
  const config: Config = { FORBID_TAGS: [...forbidden] };
  if (policy.allowedTags) {
    config.ALLOWED_TAGS = policy.allowedTags.filter((tag) => !forbidden.has(tag.toLowerCase()));
  } else {
    config.USE_PROFILES = { html: true };
  }
  if (policy.allowedAttributes) config.ALLOWED_ATTR = [...policy.allowedAttributes];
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
