// Money in minor units. The cases were the pages' own (fire-number, income-tax, loan-calc,
// meeting-cost, rent-vs-buy, savings-growth, bill-split, subscriptions, unit-price), copied here
// when their helpers moved into the kit.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  compactAmount,
  currencyPlaces,
  formatMinor,
  minorPerMajor,
  minorStep,
  toMinor,
} from '@learnwy/presentation';

test('the minor unit follows the currency: none for yen and won, three for dinars', () => {
  assert.equal(minorPerMajor('USD'), 100);
  assert.equal(minorPerMajor('CNY'), 100);
  assert.equal(minorPerMajor('JPY'), 1);
  assert.equal(minorPerMajor('krw'), 1);
  assert.equal(minorPerMajor('KWD'), 1000);
  assert.equal(minorPerMajor('pts'), 100);
});

test('typed major amounts round to whole minor units', () => {
  assert.equal(toMinor(0.29, 100), 29);
  assert.equal(toMinor(1234.5, 100), 123_450);
  assert.equal(toMinor(40_000, 100), 4_000_000);
  assert.equal(toMinor(0, 100), 0);
  assert.equal(toMinor(1234.5, minorPerMajor('JPY')), 1235);
  assert.equal(toMinor(1234.5, 1), 1235);
});

test('a store at one scale writes each currency in its own decimals and steps', () => {
  assert.equal(currencyPlaces('JPY', 3), 0);
  assert.equal(currencyPlaces('EUR', 3), 2);
  assert.equal(currencyPlaces('pts', 3), 2);
  assert.equal(currencyPlaces('KWD', 3), 3);
  assert.equal(currencyPlaces('KWD', 2), 2);
  // Thousandths (bill-split).
  assert.equal(minorStep('JPY', 3), 1000);
  assert.equal(minorStep('KRW', 3), 1000);
  assert.equal(minorStep('EUR', 3), 10);
  assert.equal(minorStep('pts', 3), 10);
  assert.equal(minorStep('KWD', 3), 1);
  assert.equal(minorStep('OMR', 3), 1);
  // Hundredths (savings-growth): a three-decimal currency still counts in hundredths.
  assert.equal(minorStep('USD', 2), 1);
  assert.equal(minorStep('JPY', 2), 100);
  assert.equal(minorStep('KWD', 2), 1);
});

test('minor units are written in their currency', () => {
  assert.equal(formatMinor('en-US', 'USD', 123_450), '$1,234.50');
  assert.equal(formatMinor('en-US', 'JPY', 1235), '\u{a5}1,235');
  assert.equal(formatMinor('en', 'GBP', 5), '£0.05');
  assert.equal(formatMinor('en', 'KRW', 50_000_000), '₩50,000,000');
  // A page that keeps fixed hundredths passes its own scale.
  assert.equal(formatMinor('en-US', 'USD', 114_285_714, { perMajor: 100 }), '$1,142,857.14');
  assert.equal(formatMinor('en-US', 'JPY', 100_000_000, { perMajor: 100 }), '¥1,000,000');
  // Stored thousandths, rounded once when shown.
  assert.equal(formatMinor('en', 'USD', 10_990 / 12, { perMajor: 1000 }), '$0.92');
  assert.match(formatMinor('en', 'KWD', 1250, { perMajor: 1000 }), /^KWD\s1\.250$/);
  assert.equal(formatMinor('en', 'pts', 1200, { perMajor: 100 }), '12.00 pts');
});

test('axis amounts are short and carry no sign', () => {
  assert.equal(compactAmount('en-US', 1_200_000), '1.2M');
  assert.equal(compactAmount('en-US', 500_000), '500K');
  assert.equal(compactAmount('en-US', 950), '950');
});
