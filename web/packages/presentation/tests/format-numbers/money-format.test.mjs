import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  currencyDigits,
  formatDecimalCurrency,
  formatMoney,
  isCurrencyCode,
} from '@learnwy/presentation';

/** The runtime's own currency text, for glyphs that differ between locales (¥ vs ￥). */
function intl(locale, currency, amount) {
  return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(amount);
}

test('decimal currency provides compact and exact displays for the same rounded amount', () => {
  for (const [locale, display, exact] of [
    ['en-US', '$20.4K', '$20,446.46'],
    ['zh-Hans', 'US$2.04\u{4e07}', 'US$20,446.46'],
  ]) {
    const raw = '20446.457195424996';
    assert.deepEqual(formatDecimalCurrency(raw, 'USD', locale), { display, exact });
    assert.deepEqual(formatDecimalCurrency(raw, 'USD', locale, { unit: 'exact' }), {
      display: exact,
      exact,
    });
  }
});

test('compact currency starts at the first unit for the locale', () => {
  for (const [locale, raw, exact] of [
    ['en-US', '999.994', '$999.99'],
    ['zh-Hans', '-9999.99', '-US$9,999.99'],
    ['de-DE', '999999.99', '999.999,99\u{a0}$'],
  ]) {
    assert.deepEqual(formatDecimalCurrency(raw, 'USD', locale), { display: exact, exact });
  }
  assert.equal(formatDecimalCurrency('999.995', 'USD', 'en-US').display, '$1K');
  assert.equal(formatDecimalCurrency('-10000', 'USD', 'zh-Hans').display, '-US$1\u{4e07}');
  assert.equal(formatDecimalCurrency('1234.99', 'USD', 'en-US').display, '$1.23K');
  assert.equal(formatDecimalCurrency('1235.00', 'USD', 'en-US').display, '$1.24K');
});

test('decimal currency rounds half cents exactly for either sign at arbitrary magnitudes', () => {
  for (const [raw, exact] of [
    ['9007199254740993.004999999999999999', '$9,007,199,254,740,993.00'],
    ['9007199254740993.005', '$9,007,199,254,740,993.01'],
    ['-9007199254740993.005', '-$9,007,199,254,740,993.01'],
    ['-9007199254740993.995', '-$9,007,199,254,740,994.00'],
    ['-.005', '-$0.01'],
    ['  +0001.  ', '$1.00'],
  ]) {
    assert.deepEqual(formatDecimalCurrency(raw, 'USD', 'en-US', { unit: 'exact' }), {
      display: exact,
      exact,
    });
  }
  const whole = 10n ** 330n;
  const huge = formatDecimalCurrency(`${whole}.125`, 'USD', 'en-US');
  assert.equal(huge.exact, `$1${',000'.repeat(110)}.13`);
  assert.equal(
    huge.display,
    new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
      notation: 'compact',
      maximumSignificantDigits: 3,
    }).format(whole),
  );
});

test('decimal currency respects minor units and localizes fractional digits', () => {
  assert.equal(formatDecimalCurrency('12.50', 'JPY', 'en-US').exact, '¥13.00');
  assert.equal(formatDecimalCurrency('1.2345', 'KWD', 'en-US').exact, 'KWD\u{a0}1.24');
  assert.equal(formatDecimalCurrency('-.005', 'USD', 'ar-EG').exact, intl('ar-EG', 'USD', -0.01));
});

test('decimal currency rejects malformed amounts and invalid Intl identifiers', () => {
  for (const raw of [
    '',
    ' ',
    '.',
    '+.',
    '-',
    '1..2',
    '1,234.00',
    '3e2',
    '0x10',
    'NaN',
    'Infinity',
    '12x',
  ]) {
    assert.equal(formatDecimalCurrency(raw, 'USD', 'en-US'), null, JSON.stringify(raw));
  }
  assert.equal(formatDecimalCurrency('1', 'US$', 'en-US'), null);
  assert.equal(formatDecimalCurrency('1', 'USD', 'en_US'), null);
});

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
