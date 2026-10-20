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

test('isCurrencyCode accepts ISO codes of the dataset only', () => {
  for (const code of ['USD', 'eur', 'CNY', 'JPY', 'KWD']) assert.equal(isCurrencyCode(code), true);
  for (const label of ['', 'pts', 'XYZ', 'US$']) assert.equal(isCurrencyCode(label), false, label);
});
