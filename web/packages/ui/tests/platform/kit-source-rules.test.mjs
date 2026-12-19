import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';
import { packagePath } from '#tests/support/package-root.mjs';

// Two layout rules every kit component keeps, checked over the kit's own sources:
// - the kit never changes the case of caller text (`uppercase` turned λ into Λ in a field label,
//   and a transform means nothing in a script without case);
// - every scroll container is a positioning context, so an absolutely positioned descendant (the
//   visually hidden status of `CopyButton`) stays inside the pane that scrolls it instead of
//   making the page scroll.

const source = packagePath('src', import.meta.url);

function files(directory) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return files(path);
    return /\.(tsx?|css)$/.test(entry.name) && !entry.name.includes('.strings.') ? [path] : [];
  });
}

const withoutComments = (text) =>
  text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');

const CASE_UTILITY = /(["'`\s])(uppercase|lowercase|capitalize)(?=["'`\s])/;
const CASE_PROPERTY = /text-transform\s*:(?!\s*none\b)/;

/** Lines that transform text case: a Tailwind case utility or a CSS `text-transform`. */
function caseTransforms(text) {
  return withoutComments(text)
    .split('\n')
    .filter((line) => CASE_UTILITY.test(line) || CASE_PROPERTY.test(line));
}

const SCROLLS = /\b(?:[a-z0-9]+:)*overflow(?:-[xy])?-(?:auto|scroll)\b/;
const POSITIONED = /\b(?:relative|absolute|fixed|sticky)\b/;

/** Class strings (one per line) that scroll without being a positioning context. */
function unpositionedScrollers(text) {
  return withoutComments(text)
    .split('\n')
    .filter((line) => SCROLLS.test(line) && !POSITIONED.test(line));
}

/** CSS selectors that scroll (`overflow…: auto|scroll`) but no rule for them sets `position`. */
function unpositionedCssScrollers(css) {
  const rules = [...withoutComments(css).matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(
    ([, selector, body]) => ({
      selectors: selector.split(',').map((part) => part.trim()),
      body,
    }),
  );
  const positioned = new Set(
    rules
      .filter((rule) => /(^|;|\s)position\s*:/.test(rule.body))
      .flatMap((rule) => rule.selectors),
  );
  return rules
    .filter((rule) => /overflow(-[xy])?\s*:\s*(auto|scroll)/.test(rule.body))
    .flatMap((rule) => rule.selectors)
    .filter((selector) => !positioned.has(selector));
}

test('the case check rejects a case utility and passes text that keeps its case', () => {
  assert.equal(caseTransforms('<label className="text-fs-2 uppercase text-fg-dim">').length, 1);
  assert.equal(caseTransforms('.x { text-transform: uppercase; }').length, 1);
  assert.deepEqual(caseTransforms('<label className="text-fs-3 font-semibold">'), []);
  assert.deepEqual(caseTransforms('.x { text-transform: none; }'), []);
});

test('the scroller check rejects an unpositioned pane and passes a positioned one', () => {
  assert.equal(unpositionedScrollers('className="min-h-0 lg:overflow-y-auto"').length, 1);
  assert.deepEqual(unpositionedScrollers('className="relative min-h-0 lg:overflow-y-auto"'), []);
  assert.deepEqual(
    unpositionedCssScrollers('.pane { overflow-y: auto; }\n.other { position: relative; }'),
    ['.pane'],
  );
  assert.deepEqual(
    unpositionedCssScrollers(
      '.pane { position: relative; }\n@media (x) { .pane { overflow-y: auto; } }',
    ),
    [],
  );
});

test('no kit source changes the case of caller text', () => {
  const found = files(source).flatMap((path) =>
    caseTransforms(readFileSync(path, 'utf8')).map(
      (line) => `${relative(source, path)}: ${line.trim()}`,
    ),
  );
  assert.deepEqual(found, []);
});

test('every kit scroll container is a positioning context', () => {
  const found = files(source).flatMap((path) => {
    const text = readFileSync(path, 'utf8');
    const lines = path.endsWith('.css')
      ? unpositionedCssScrollers(text)
      : unpositionedScrollers(text);
    return lines.map((line) => `${relative(source, path)}: ${line.trim()}`);
  });
  assert.deepEqual(found, []);
});
