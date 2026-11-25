import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { packagePath, repoSiblingPath } from '../support/package-root.mjs';

// Slice 3 of lwy's docs/arch/18-client-alignment.md moved the token blocks out of styles.css
// into a generated tokens.css (now `@learnwy/presentation/tokens.css`, rendered from lwy-design's
// design/tokens.json). Every consumer must see the same custom properties, with the same values,
// under the same selectors and media conditions.
const before = readFileSync(
  packagePath('tests/fixtures/styles-tokens-before.css', import.meta.url),
  'utf8',
);
const generated = readFileSync(
  fileURLToPath(import.meta.resolve('@learnwy/presentation/tokens.css')),
  'utf8',
);
const styles = readFileSync(packagePath('src/styles.css', import.meta.url), 'utf8');

/** Parse CSS into `(media | selector | property) → value` for every declaration. */
function declarations(css) {
  const source = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = new Map();
  const walk = (text, media) => {
    let i = 0;
    while (i < text.length) {
      const open = text.indexOf('{', i);
      if (open < 0) break;
      const prelude = text
        .slice(i, open)
        .replace(/^[\s\S]*;/, '')
        .trim();
      let depth = 1;
      let close = open + 1;
      for (; close < text.length && depth > 0; close++) {
        if (text[close] === '{') depth++;
        else if (text[close] === '}') depth--;
      }
      const body = text.slice(open + 1, close - 1);
      if (prelude.startsWith('@media')) {
        walk(body, prelude.replace(/\s+/g, ' '));
      } else {
        for (const decl of body.split(';')) {
          const colon = decl.indexOf(':');
          if (colon < 0) continue;
          const property = decl.slice(0, colon).trim();
          const value = decl
            .slice(colon + 1)
            .trim()
            .replace(/\s+/g, ' ');
          out.set(`${media} | ${prelude.replace(/\s+/g, ' ')} | ${property}`, value);
        }
      }
      i = close;
    }
  };
  walk(source, '');
  return out;
}

/** The `:root` token rules that styles.css itself still declares (font stacks and motion). */
function rootRules(css) {
  const map = declarations(css);
  return new Map([...map].filter(([key]) => key.startsWith(' | :root')));
}

test('the generated tokens equal the former styles.css blocks, selector by selector', () => {
  const expected = declarations(before);
  const actual = new Map([...declarations(generated), ...rootRules(styles)]);
  const added = [...actual.keys()].filter((key) => !expected.has(key));
  // Added since the former blocks: the per-palette swatches (each palette's light accent, for
  // the palette picker), the backdrop and the popover and dialog elevations, the code-block
  // roles (the background per mode), the large card radius, the spacing scale shared with Apple,
  // the compact font-size scale, the display sizes above it, and the web motion scale.
  assert.deepEqual(added, [
    ...['cobalt', 'plum', 'slate', 'tide'].map((p) => ` | :root | --palette-swatch-${p}`),
    ' | :root | --backdrop',
    ' | :root | --code-bg',
    ' | :root | --code-fg',
    ' | :root | --shadow-dialog',
    ' | :root | --shadow-popover',
    ' | :root | --radius-lg',
    ...Array.from({ length: 8 }, (_, i) => ` | :root | --space-${i + 1}`),
    ...Array.from({ length: 4 }, (_, i) => ` | :root | --font-size-${i + 1}`),
    ...['display', 'display-lg', 'display-sm', 'heading', 'title'].map(
      (n) => ` | :root | --font-size-${n}`,
    ),
    ' | :root[data-theme="dark"] | --code-bg',
    '@media (prefers-color-scheme: dark) | :root:not([data-theme="light"]) | --code-bg',
    ...['fast', 'base', 'ease'].map((name) => ` | :root | --motion-${name}`),
  ]);
  for (const [palette, hex] of [
    ['cobalt', '#046dff'],
    ['tide', '#087e80'],
    ['slate', '#4b627d'],
    ['plum', '#8054bc'],
  ]) {
    assert.equal(actual.get(` | :root | --palette-swatch-${palette}`), hex, palette);
  }
  // Changed since the former blocks, user-approved for WCAG AA (2026-10-11): cobalt's light
  // accent and the light status colors. The refreshed surfaces and shadows follow below.
  const changed = new Map([
    [' | :root | --palette-light', '#046dff'],
    [' | :root | --ok', '#0c7c46'],
    [' | :root | --warn', '#986310'],
    [' | :root | --crit', '#cb2d2d'],
  ]);
  // Only the surface roles were redesigned. Keep the historical contract for every other role.
  const surfaces = {
    light: {
      bg: '#f7f8fa',
      panel: '#ffffff',
      'panel-2': '#f1f3f6',
      border: '#e5e7eb',
      'border-strong': '#d1d5db',
      fg: '#111827',
      'fg-muted': '#4b5563',
      'fg-dim': '#686f7d',
      shadow: '0 1px 2px rgba(15,23,42,.04), 0 1px 3px rgba(15,23,42,.03)',
    },
    dark: {
      bg: '#0b0e14',
      panel: '#121720',
      'panel-2': '#0e121a',
      border: '#1f2735',
      'border-strong': '#2e3a4e',
      fg: '#f1f5f9',
      'fg-muted': '#94a3b8',
      'fg-dim': '#7c8aa0',
      shadow: '0 1px 1px rgba(0,0,0,.24), 0 1px 2px rgba(0,0,0,.18)',
    },
  };
  for (const [selector, roles] of [
    [' | :root', surfaces.light],
    [' | :root[data-theme="dark"]', surfaces.dark],
    ['@media (prefers-color-scheme: dark) | :root:not([data-theme="light"])', surfaces.dark],
  ]) {
    for (const [role, value] of Object.entries(roles))
      changed.set(`${selector} | --${role}`, value);
  }
  for (const [key, value] of expected) {
    assert.equal(actual.get(key), changed.get(key) ?? value, key);
  }
  assert.equal(expected.size, actual.size - added.length);
});

test('styles.css imports the generated file and keeps no color literal in a token block', () => {
  assert.match(styles, /@import "@learnwy\/presentation\/tokens\.css";/);
  for (const [key, value] of rootRules(styles)) {
    assert.ok(
      ['--mono', '--sans', '--motion-fast', '--motion-base', '--motion-ease'].some((name) =>
        key.endsWith(`| ${name}`),
      ),
      `${key}: ${value}`,
    );
  }
  assert.ok(!/\[data-palette=|\[data-theme=/.test(styles.replace(/\/\*[\s\S]*?\*\//g, '')));
});

test('reduced motion removes both transition durations', () => {
  const tokens = declarations(styles);
  for (const [name, duration] of [
    ['fast', '140ms'],
    ['base', '220ms'],
  ]) {
    assert.equal(tokens.get(` | :root | --motion-${name}`), duration);
    assert.equal(
      tokens.get(`@media (prefers-reduced-motion: reduce) | :root | --motion-${name}`),
      '0ms',
    );
  }
  assert.equal(tokens.get(' | :root | --motion-ease'), 'cubic-bezier(0.2, 0, 0, 1)');
});

test('text-fs-1 … text-fs-4 resolve to the former arbitrary sizes 10, 11, 12, 13 px', () => {
  const tokens = declarations(generated);
  const theme = styles.slice(styles.indexOf('@theme inline'));
  for (const [step, px] of [
    [1, '10px'],
    [2, '11px'],
    [3, '12px'],
    [4, '13px'],
  ]) {
    assert.equal(tokens.get(` | :root | --font-size-${step}`), px, `step ${step}`);
    assert.ok(theme.includes(`--text-fs-${step}: var(--font-size-${step});`), `text-fs-${step}`);
  }
});

test('every generated font size is a text-fs-* class, and the display sizes sit above the scale', () => {
  const tokens = declarations(generated);
  const theme = styles.slice(styles.indexOf('@theme inline'));
  const sizes = [...tokens].filter(([key]) => key.startsWith(' | :root | --font-size-'));
  const top = Number.parseFloat(tokens.get(' | :root | --font-size-4'));
  for (const [key, value] of sizes) {
    const name = key.slice(' | :root | --font-size-'.length);
    assert.ok(theme.includes(`--text-fs-${name}: var(--font-size-${name});`), `text-fs-${name}`);
    if (!/^\d+$/.test(name)) assert.ok(Number.parseFloat(value) > top, `${name} above the scale`);
  }
  assert.equal(tokens.get(' | :root | --font-size-title'), '17px');
});

test('the generated stylesheet stands alone without Tailwind', () => {
  assert.ok(!/@import|@theme|@tailwind|@apply/.test(generated));
});

test('the Tailwind theme mapping keeps every utility name', () => {
  const theme = styles.slice(styles.indexOf('@theme inline'));
  for (const role of [
    'bg',
    'panel',
    'panel-2',
    'border',
    'border-strong',
    'fg',
    'fg-muted',
    'fg-dim',
    'accent',
    'accent-fg',
    'accent-soft',
    'ok',
    'warn',
    'crit',
    'info',
    'sidebar',
    'sidebar-fg',
  ]) {
    assert.ok(theme.includes(`--color-${role}: var(--${role});`), role);
  }
});

test('the token resource defines every role in both modes', () => {
  // The resource lives in the shared lwy-design library, mounted next to this repository.
  const tokens = JSON.parse(
    readFileSync(repoSiblingPath('design', 'design/tokens.json', import.meta.url), 'utf8'),
  );
  const roles = (mode) => Object.keys(tokens.semantic[mode]).sort();
  assert.deepEqual(roles('light'), roles('dark'));
  for (const palette of Object.values(tokens.palette)) {
    for (const modes of Object.values(palette))
      assert.deepEqual(Object.keys(modes).sort(), ['dark', 'light']);
  }
});
