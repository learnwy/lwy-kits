import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  catalogLanguage,
  formatNumber,
  preferenceChoices,
  preferenceLabel,
  translate,
} from '@learnwy/presentation';

// A dictionary of the shape `lwy-i18n` now generates: stable id → per-language message.
const dictionary = {
  'list.itemCount': { en: '{count} items', 'zh-Hans': '{count} 项' },
  'demo.literalBraces': { en: '{{literal}} {name}', 'zh-Hans': '{{字面}} {name}' },
};

test('translate interpolates and preserves unknown content', () => {
  assert.equal(translate('zh-CN', dictionary, 'list.itemCount', { count: 7 }), '7 项');
  assert.equal(translate('en', dictionary, 'list.itemCount', { count: 7 }), '7 items');
  // An id the catalog does not carry renders as itself (user-owned / stale-bundle passthrough).
  assert.equal(translate('zh-CN', dictionary, 'user.ownedText'), 'user.ownedText');
  // Own-property lookup keeps prototype names as passthrough text, not inherited members.
  assert.equal(translate('zh-CN', dictionary, 'toString'), 'toString');
  assert.equal(translate('zh-CN', dictionary, '__proto__'), '__proto__');
  assert.equal(translate('en', dictionary, 'demo.toStringBlock', {}), 'demo.toStringBlock');
});

test('translate formats numbers for the locale and reads doubled braces as literal', () => {
  assert.equal(translate('en', dictionary, 'list.itemCount', { count: 12345.5 }), '12,345.5 items');
  assert.equal(translate('zh-CN', dictionary, 'list.itemCount', { count: 1234 }), '1,234 项');
  assert.equal(translate('en', dictionary, 'list.itemCount', { count: '1234' }), '1234 items');
  assert.equal(
    translate('en', dictionary, 'demo.literalBraces', { name: 'x', literal: 'no' }),
    '{literal} x',
  );
  assert.equal(translate('zh-CN', dictionary, 'demo.literalBraces', { name: 'x' }), '{字面} x');
  assert.equal(formatNumber('en', 1000000), '1,000,000');
});

test('a plural block takes the branch of the count’s category, with # as the count', () => {
  const filesId = 'files.heading';
  const plurals = {
    [filesId]: {
      en: '{count, plural, one {# file} other {# files}} in {dir}',
      'zh-Hans': '{dir} 中有 {count, plural, other {# 个文件}}',
    },
  };
  assert.equal(translate('en', plurals, filesId, { count: 1, dir: 'src' }), '1 file in src');
  assert.equal(translate('en', plurals, filesId, { count: 0, dir: 'src' }), '0 files in src');
  assert.equal(translate('en', plurals, filesId, { count: 1200, dir: 'a' }), '1,200 files in a');
  assert.equal(translate('zh-CN', plurals, filesId, { count: 1, dir: 'src' }), 'src 中有 1 个文件');
  // A count that is not a number reads the `other` branch as written.
  assert.equal(translate('en', plurals, filesId, { count: 'many', dir: 'x' }), 'many files in x');
  // Braces around a block keep their meaning, and a block's own closing braces are structural.
  assert.equal(
    translate('en', {}, 'demo.trailingBraces', {
      n: 2,
      kind: 'run',
    }),
    'demo.trailingBraces',
  );
});

test('a text that only looks like a block stays as written', () => {
  assert.equal(translate('en', {}, 'demo.pluralOnly', { n: 1 }), 'demo.pluralOnly');
  assert.equal(translate('en', {}, 'demo.selectOnly', { n: 1 }), 'demo.selectOnly');
});

test('the zh-CN locale reads the zh-Hans catalog language', () => {
  assert.equal(catalogLanguage('zh-CN'), 'zh-Hans');
  assert.equal(catalogLanguage('en'), 'en');
});

test('every mode and language choice has a label; languages are named in themselves', () => {
  for (const mode of preferenceChoices.mode) {
    assert.ok(preferenceLabel('en', 'mode', mode).length > 0);
  }
  assert.equal(preferenceLabel('en', 'mode', 'system'), 'Auto');
  assert.equal(preferenceLabel('en', 'mode', 'dark'), 'Dark');
  assert.equal(preferenceLabel('zh-CN', 'mode', 'dark'), '深色');
  for (const language of ['en', 'zh-CN']) {
    assert.equal(
      preferenceLabel('en', 'language', language),
      preferenceLabel('zh-CN', 'language', language),
    );
  }
  assert.notEqual(
    preferenceLabel('en', 'language', 'system'),
    preferenceLabel('zh-CN', 'language', 'system'),
  );
});
