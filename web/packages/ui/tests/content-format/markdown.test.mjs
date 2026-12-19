import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createSsrLoader } from '@learnwy/tooling/ssr-loader';
import { JSDOM } from 'jsdom';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createServer } from 'vite';
import { packagePath } from '#tests/support/package-root.mjs';

// DOMPurify binds the global window when it loads, so the DOM exists before the component does.
globalThis.window = new JSDOM('').window;
const loader = await createSsrLoader({
  createServer,
  root: packagePath('.', import.meta.url),
});
after(() => loader.close());
const { Markdown } = await loader.load('/src/components/markdown/markdown.tsx');

const render = (source) => renderToStaticMarkup(createElement(Markdown, { source }));

test('a heading offset nests embedded headings under the page’s, capped at h6', () => {
  const html = renderToStaticMarkup(
    createElement(Markdown, { source: '# One\n\n###### Six\n\n## Two', headingOffset: 1 }),
  );
  assert.match(html, /<h2[^>]*>One<\/h2>/);
  assert.match(html, /<h3[^>]*>Two<\/h3>/);
  assert.match(html, /<h6[^>]*>Six<\/h6>/);
  assert.doesNotMatch(html, /<h1/);
});

test('Markdown drops forbidden tags and event handlers but keeps the content', () => {
  const html = render(
    [
      '# Title',
      '',
      'Text with <img src="x" onerror="alert(1)"> and <a href="https://example.invalid" onclick="steal()">a link</a>.',
      '',
      '<script>alert(2)</script>',
      '<style>body { display: none }</style>',
      '<iframe src="https://example.invalid"></iframe>',
      '<base href="https://example.invalid/">',
      '<link rel="stylesheet" href="https://example.invalid/x.css">',
    ].join('\n'),
  );
  assert.match(html, /<h1[^>]*>Title<\/h1>/);
  assert.match(html, /<a href="https:\/\/example\.invalid">a link<\/a>/);
  for (const forbidden of [/<script/i, /<style/i, /<iframe/i, /<base/i, /<link/i, /\son\w+=/i]) {
    assert.doesNotMatch(html, forbidden, String(forbidden));
  }
});

test('Markdown gives headings GitHub-style slug ids only when asked, deduplicated', () => {
  const source =
    '# Getting started\n\n## Install & run!\n\n## Install & run!\n\n### Café über\n\n[x](#install--run)';
  assert.doesNotMatch(render(source), /<h\d id=/);
  const html = renderToStaticMarkup(createElement(Markdown, { source, headingIds: true }));
  assert.match(html, /<h1 id="getting-started">/);
  assert.match(html, /<h2 id="install--run">/);
  assert.match(html, /<h2 id="install--run-1">/);
  // Letters outside ASCII stay, as GitHub keeps them.
  assert.match(html, /<h3 id="café-über">/);
  assert.match(html, /<a href="#install--run">/);
});

test('Markdown keeps wrapping tables for horizontal scrolling', () => {
  const html = render('| a | b |\n| - | - |\n| 1 | 2 |');
  assert.match(html, /<div class="lwy-md-table-wrap"><table>/);
});
