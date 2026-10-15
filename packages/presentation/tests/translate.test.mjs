import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  catalogLanguage,
  formatNumber,
  preferenceChoices,
  preferenceLabel,
  preferenceLabels,
  translate,
} from '@lwy/presentation';

// A dictionary of the shape `lwy-i18n` generates: English source text → Simplified Chinese.
const dictionary = {
  '{count} items': '{count} 项',
  '{{literal}} {name}': '{{字面}} {name}',
};

test('translate interpolates and preserves unknown content', () => {
  assert.equal(translate('zh-CN', dictionary, '{count} items', { count: 7 }), '7 项');
  assert.equal(translate('en', dictionary, '{count} items', { count: 7 }), '7 items');
  assert.equal(translate('zh-CN', dictionary, 'User owned text'), 'User owned text');
  assert.equal(translate('zh-CN', dictionary, 'toString'), 'toString');
  assert.equal(translate('zh-CN', dictionary, '__proto__'), '__proto__');
  assert.equal(translate('en', dictionary, '{toString}', {}), '{toString}');
});

test('translate formats numbers for the locale and reads doubled braces as literal', () => {
  assert.equal(translate('en', dictionary, '{count} items', { count: 12345.5 }), '12,345.5 items');
  assert.equal(translate('zh-CN', dictionary, '{count} items', { count: 1234 }), '1,234 项');
  assert.equal(translate('en', dictionary, '{count} items', { count: '1234' }), '1234 items');
  assert.equal(
    translate('en', dictionary, '{{literal}} {name}', { name: 'x', literal: 'no' }),
    '{literal} x',
  );
  assert.equal(translate('zh-CN', dictionary, '{{literal}} {name}', { name: 'x' }), '{字面} x');
  assert.equal(formatNumber('en', 1000000), '1,000,000');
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
  assert.equal(preferenceLabel('zh-CN', 'mode', 'dark'), preferenceLabels.Dark);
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
