import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { ALWAYS_FORBIDDEN_TAGS, headingSlugger, renderMarkdown, sanitizerConfig } =
  await loader.load('/src/markdown.ts');

test('the heading slugger takes the first free suffix, as GitHub does', () => {
  const slug = headingSlugger();
  assert.deepEqual(['A', 'A', 'A 1', 'Install & run!', '???'].map(slug), [
    'a',
    'a-1',
    'a-1-1',
    'install--run',
    '',
  ]);
});

test('without a policy the HTML profile applies and active content is forbidden', () => {
  const config = sanitizerConfig();
  assert.deepEqual(config.USE_PROFILES, { html: true });
  assert.equal(config.ALLOWED_TAGS, undefined);
  assert.deepEqual(config.FORBID_TAGS, [...ALWAYS_FORBIDDEN_TAGS]);
});

test('an allow-list can never admit an always-forbidden tag or an event handler, in any case', () => {
  const config = sanitizerConfig({
    allowedTags: ['p', 'SCRIPT', 'a', 'iframe', 'style', 'base', 'Link', 'meta'],
    allowedAttributes: ['href', 'onerror', 'ONCLICK', 'title'],
  });
  assert.deepEqual(config.ALLOWED_TAGS, ['p', 'a']);
  assert.deepEqual(config.ALLOWED_ATTR, ['href', 'title']);
  assert.equal(config.USE_PROFILES, undefined);
});

test('an attribute allow-list without a tag allow-list is refused, not silently ignored', () => {
  assert.throws(() => sanitizerConfig({ allowedAttributes: ['href'] }), /needs allowedTags/);
});

test('extra forbidden tags add to the fixed set without duplicates, in any case', () => {
  const config = sanitizerConfig({ forbidTags: ['img', 'SCRIPT', 'form'] });
  assert.deepEqual(config.FORBID_TAGS, [...ALWAYS_FORBIDDEN_TAGS, 'img', 'form']);
  const allowed = sanitizerConfig({ allowedTags: ['p', 'img'], forbidTags: ['IMG'] });
  assert.deepEqual(allowed.ALLOWED_TAGS, ['p']);
});

test('without a browser DOM rendering fails closed instead of returning raw HTML', () => {
  assert.throws(() => renderMarkdown('<script>alert(1)</script>'), /browser DOM/);
});
