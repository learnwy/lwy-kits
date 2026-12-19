import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  durationPartsText,
  durationPartText,
  durationText,
  formatBytes,
  formatCompactCount,
  formatPercent,
  formatShare,
  numberFormat,
  significant,
} from '@learnwy/presentation';

test('numberFormat reuses one formatter per locale and options', () => {
  assert.equal(
    numberFormat('en', { maximumFractionDigits: 1 }),
    numberFormat('en', { maximumFractionDigits: 1 }),
  );
  assert.notEqual(numberFormat('en'), numberFormat('zh-CN'));
  assert.equal(numberFormat('en', { maximumFractionDigits: 1 }).format(1234.56), '1,234.6');
});

test('compact counts use locale units and retain the full grouped count', () => {
  for (const [locale, billions, thousands] of [
    ['en-US', '55.1B', '12K'],
    ['zh-Hans', '551\u{4ebf}', '1.2\u{4e07}'],
  ]) {
    assert.deepEqual(formatCompactCount(55_100_000_000, locale), {
      display: billions,
      exact: '55,100,000,000',
    });
    assert.deepEqual(formatCompactCount(12_000n, locale), { display: thousands, exact: '12,000' });
    assert.deepEqual(formatCompactCount(12_000n, locale, { unit: 'exact' }), {
      display: '12,000',
      exact: '12,000',
    });
  }
});

test('compact counts honor the magnitude cutoff and optional fraction digits', () => {
  assert.deepEqual(formatCompactCount(-999.123, 'en-US', { maximumFractionDigits: 0 }), {
    display: '-999.123',
    exact: '-999.123',
  });
  assert.equal(formatCompactCount(-1000n, 'en-US').display, '-1K');
  assert.equal(formatCompactCount(12_345, 'en-US').display, '12.35K');
  assert.equal(formatCompactCount(12_345, 'en-US', { maximumFractionDigits: 0 }).display, '12K');
  assert.equal(formatCompactCount(9007199254740993n, 'en-US').exact, '9,007,199,254,740,993');
});

test('percent values use the 0–100 scale and the requested precision', () => {
  for (const locale of ['en-US', 'zh-Hans']) {
    assert.equal(formatPercent(99.4, locale), '99.4%');
    assert.equal(formatPercent(62, locale), '62%');
    assert.equal(formatPercent(99.96, locale), '100%');
    assert.equal(formatPercent(99.96, locale, { maximumFractionDigits: 2 }), '99.96%');
    assert.equal(formatPercent(62.75, locale, { maximumFractionDigits: 0 }), '63%');
  }
  assert.equal(formatPercent(-0.5, 'de-DE'), '-0,5\u{a0}%');
});

test('significant rounds to significant digits and leaves 0 and non-finite values alone', () => {
  assert.equal(significant(1234.5), 1230);
  assert.equal(significant(0.000123456, 2), 0.00012);
  assert.equal(significant(0), 0);
  assert.ok(Number.isNaN(significant(Number.NaN)));
  assert.equal(significant(Number.POSITIVE_INFINITY), Number.POSITIVE_INFINITY);
});

test('shares are percentages with one decimal', () => {
  assert.equal(formatShare('en-US', 0.8), '80%');
  assert.equal(formatShare('en-US', 1 / 3), '33.3%');
  assert.equal(formatShare('en-US', 1), '100%');
  assert.equal(formatShare('en-US', 0), '0%');
  assert.equal(formatShare('en-US', 1 / 3, { decimals: 0 }), '33%');
});

test('a share below 1 never shows as 100%, nor one above 0 as 0%', () => {
  assert.equal(formatShare('en-US', 0.9996), '99.96%');
  assert.equal(formatShare('en-US', 0.99999), '99.999%');
  assert.equal(formatShare('en-US', 0.0004), '0.04%');
  assert.equal(formatShare('en-US', 0.9994), '99.9%');
  assert.equal(formatShare('en-US', 0.996, { decimals: 0 }), '99.6%');
});

test('byte sizes: si counts in 1000s as kB, iec in 1024s as KiB', () => {
  assert.equal(formatBytes('en', 950, { base: 'si' }), '950 B');
  assert.equal(formatBytes('en', 1000, { base: 'si' }), '1 kB');
  assert.equal(formatBytes('en', 1536, { base: 'si' }), '1.54 kB');
  assert.equal(formatBytes('en', 1536, { base: 'iec' }), '1.5 KiB');
  assert.equal(formatBytes('en', 1023, { base: 'iec' }), '1,023 B');
  assert.equal(formatBytes('en', 12_345_678, { base: 'si' }), '12.3 MB');
  assert.equal(formatBytes('en', 5 * 1024 ** 3, { base: 'iec' }), '5 GiB');
  assert.equal(formatBytes('en', 0, { base: 'iec' }), '0 B');
});

test('a byte size that rounds up to the next unit moves into it', () => {
  assert.equal(formatBytes('en', 999_999, { base: 'si' }), '1 MB');
  assert.equal(formatBytes('en', 1024 * 1024 - 1, { base: 'iec' }), '1 MiB');
  assert.equal(formatBytes('en', 999_400, { base: 'si' }), '999 kB');
});

test('byte sizes keep their sign, cap at exabytes, and write numbers for the locale', () => {
  assert.equal(formatBytes('en', -2048, { base: 'iec' }), '-2 KiB');
  assert.match(formatBytes('en', 5e21, { base: 'si' }), / EB$/);
  assert.equal(formatBytes('de', 1536, { base: 'si' }), '1,54 kB');
});

test('duration parts read in the locale, with the value formatted for it', () => {
  assert.equal(durationPartText('en', { unit: 'min', value: 43 }), '43 min');
  assert.equal(durationPartText('en', { unit: 'ms', value: 1500 }), '1,500 ms');
  assert.equal(durationPartText('zh-CN', { unit: 'h', value: 8 }), '8 \u{5c0f}\u{65f6}');
  assert.equal(
    durationPartsText('en', [
      { unit: 'h', value: 1 },
      { unit: 's', value: 3.5 },
    ]),
    '1 h 3.5 s',
  );
});

test('durationText words a duration in seconds, and has no words for one that never ends', () => {
  assert.equal(durationText('en', 2592), '43 min 12 s');
  assert.equal(durationText('en', 0.864), '864 ms');
  assert.equal(durationText('en', 0), '0 s');
  assert.equal(durationText('zh-CN', 90), '1 \u{5206}\u{949f}30 \u{79d2}');
  assert.equal(durationText('en', Number.POSITIVE_INFINITY), undefined);
  assert.equal(durationText('en', -1), undefined);
});
