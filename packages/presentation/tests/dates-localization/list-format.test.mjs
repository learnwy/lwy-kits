import assert from 'node:assert/strict';
import { test } from 'node:test';
import { formatList } from '@learnwy/presentation';

test('formatList joins a list as a phrase of the locale', () => {
  assert.equal(formatList(['red', 'green', 'blue'], 'en'), 'red, green, and blue');
  assert.equal(formatList(['red', 'green'], 'en'), 'red and green');
  assert.equal(formatList(['red'], 'en'), 'red');
  assert.equal(formatList([], 'en'), '');
  // Chinese joins with the enumeration comma and 和, never ", ".
  const zh = formatList(['红', '绿', '蓝'], 'zh-CN');
  assert.ok(!zh.includes(', '), zh);
  assert.ok(zh.includes('、') && zh.includes('和'), zh);
});

test('formatList takes the list type and style', () => {
  assert.equal(formatList(['a', 'b', 'c'], 'en', { type: 'disjunction' }), 'a, b, or c');
  assert.equal(formatList(['3 ft', '7 in'], 'en', { type: 'unit' }), '3 ft, 7 in');
  assert.equal(formatList(['a', 'b', 'c'], 'en', { type: 'unit', style: 'narrow' }), 'a b c');
  assert.ok(formatList(['红', '绿'], 'zh-CN', { type: 'disjunction' }).includes('或'));
});
