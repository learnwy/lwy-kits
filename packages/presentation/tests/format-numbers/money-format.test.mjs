import assert from 'node:assert/strict';
import { test } from 'node:test';
import { currencyDigits, formatMoney, isCurrencyCode } from '@learnwy/presentation';

/** The runtime's own currency text, for glyphs that differ between locales (¥ vs ￥). */
function intl(locale, currency, amount) {
  return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(amount);
}

test('formatMoney writes USD, EUR, and CNY with two decimals in en and zh-CN', () => {
  assert.equal(formatMoney('en', 'USD', 1234.5), '$1,234.50');
  assert.equal(formatMoney('en', 'EUR', 1234.56), '€1,234.56');
  assert.equal(formatMoney('en', 'CNY', 0.05), 'CN¥0.05');
  for (const currency of ['USD', 'EUR', 'CNY']) {
    assert.equal(formatMoney('zh-CN', currency, 1234.56), intl('zh-CN', currency, 1234.56));
    assert.match(formatMoney('zh-CN', currency, 1234.56), /1,234\.56/);
  }
});

test('formatMoney shows a zero-decimal currency without decimals', () => {
  for (const locale of ['en', 'zh-CN']) {
    const text = formatMoney(locale, 'JPY', 1200);
    assert.equal(text, intl(locale, 'JPY', 1200));
    assert.doesNotMatch(text, /\./);
    assert.match(text, /1,200$/);
  }
  assert.equal(currencyDigits('JPY'), 0);
});

test('formatMoney shows three decimals for KWD', () => {
  assert.equal(currencyDigits('KWD'), 3);
  assert.match(formatMoney('en', 'KWD', 1.5), /1\.500$/);
});

test('extraDecimals adds one more decimal only when the value has it', () => {
  assert.equal(formatMoney('en', 'USD', 0.123, { extraDecimals: 1 }), '$0.123');
  assert.equal(formatMoney('en', 'USD', 12.9, { extraDecimals: 1 }), '$12.90');
  assert.equal(formatMoney('en', 'USD', 0.1234, { extraDecimals: 1 }), '$0.123');
  assert.equal(formatMoney('en', 'JPY', 12.3, { extraDecimals: 1 }), '¥12.3');
});

test('a label that is not an ISO code follows a grouped two-decimal number', () => {
  assert.equal(formatMoney('en', 'pts', 12), '12.00 pts');
  assert.equal(formatMoney('en', 'pts', 1234.5), '1,234.50 pts');
  assert.equal(formatMoney('en', '', 12), '12.00');
  assert.equal(currencyDigits('pts'), 2);
});

test('a code in lower case is still the currency', () => {
  assert.equal(formatMoney('en', 'eur', 5), '€5.00');
});

test('compact notation writes an amount short with its sign, at most one decimal', () => {
  const compact = { notation: 'compact' };
  assert.equal(formatMoney('en', 'CNY', 500_000, compact), 'CN¥500K');
  assert.equal(formatMoney('en', 'CNY', 1_250_000, compact), 'CN¥1.3M');
  assert.equal(formatMoney('en', 'USD', 1500, compact), '$1.5K');
  assert.equal(formatMoney('en', 'usd', 0, compact), '$0');
  assert.equal(formatMoney('en', 'JPY', 12_000_000, compact), '¥12M');
  assert.equal(
    formatMoney('zh-CN', 'CNY', 500_000, compact),
    new Intl.NumberFormat('zh-CN', {
      style: 'currency',
      currency: 'CNY',
      notation: 'compact',
      maximumFractionDigits: 1,
    }).format(500_000),
  );
  assert.equal(formatMoney('en', 'pts', 500_000, compact), '500K pts');
  // extraDecimals belongs to the standard notation, and the two never share a cached format.
  assert.equal(formatMoney('en', 'USD', 1500, { ...compact, extraDecimals: 2 }), '$1.5K');
  assert.equal(formatMoney('en', 'USD', 1500), '$1,500.00');
});

test('isCurrencyCode accepts ISO codes of the dataset only', () => {
  for (const code of ['USD', 'eur', 'CNY', 'JPY', 'KWD']) assert.equal(isCurrencyCode(code), true);
  for (const label of ['', 'pts', 'XYZ', 'US$']) assert.equal(isCurrencyCode(label), false, label);
});
