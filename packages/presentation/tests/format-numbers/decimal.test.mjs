// Exact decimals. The cases were the pages' own (bill-split, subscriptions, discount-calc,
// unit-price, time-sum, electricity-bill), copied here when their parsers moved into the kit.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { decimalPlaceholder, decimalText, parseDecimal } from '@learnwy/presentation';

const cents = (text, options = {}) => parseDecimal(text, { places: 2, ...options });

test('typed amounts become exact scaled integers, read digit by digit', () => {
  assert.equal(cents('12.9'), 1290);
  assert.equal(cents(' 0,05 '), 5);
  assert.equal(cents('7'), 700);
  assert.equal(cents('.5'), 50);
  assert.equal(cents(' 7. '), 700);
  // 0.29 * 100 is 28.999… in floating point; the text is read digit by digit instead.
  assert.equal(cents('0.29'), 29);
  assert.equal(parseDecimal('1.250', { places: 3 }), 1250);
  assert.equal(parseDecimal('1,25', { places: 3 }), 1250);
});

test('anything but plain digits with at most the allowed decimals is refused', () => {
  for (const text of ['', '.', '1.234', '-3', '1e3', 'abc', '1 000', '1234567890', '12.505']) {
    assert.equal(cents(text), undefined, text);
  }
  assert.equal(parseDecimal('1.2505', { places: 3 }), undefined);
});

test('the whole digits are capped, nine by default', () => {
  assert.equal(cents('123456789'), 12_345_678_900);
  assert.equal(cents('1234567890'), undefined);
  assert.equal(cents('1234567', { maxWholeDigits: 7 }), 123_456_700);
  assert.equal(cents('12345678', { maxWholeDigits: 7 }), undefined);
});

test('at 0 places a trailing separator is refused unless the page accepts it', () => {
  assert.equal(parseDecimal('980', { places: 0 }), 980);
  assert.equal(parseDecimal('980.5', { places: 0 }), undefined);
  assert.equal(parseDecimal('980.', { places: 0 }), undefined);
  assert.equal(parseDecimal('.', { places: 0 }), undefined);
  assert.equal(parseDecimal('980.', { places: 0, trailingSeparator: 'accept' }), 980);
  assert.equal(parseDecimal('980,', { places: 0, trailingSeparator: 'accept' }), 980);
  assert.equal(parseDecimal('980.5', { places: 0, trailingSeparator: 'accept' }), undefined);
  assert.equal(parseDecimal('.', { places: 0, trailingSeparator: 'accept' }), undefined);
});

test('a store at one scale reads every currency’s decimals into it', () => {
  // Thousandths, as bill-split and subscriptions keep them.
  const stored = (text, places) =>
    parseDecimal(text, { places, scale: 3, trailingSeparator: 'accept' });
  assert.equal(stored('12.9', 2), 12_900);
  assert.equal(stored(' 0,05 ', 2), 50);
  assert.equal(stored('0.29', 2), 290);
  assert.equal(stored('1200', 0), 1_200_000);
  assert.equal(stored('980.', 0), 980_000);
  assert.equal(stored('12.5', 0), undefined);
  assert.equal(stored('1.250', 2), undefined);
  assert.equal(stored('1.250', 3), 1250);
  assert.equal(stored('0.005', 3), 5);
});

test('a maximum refuses a larger value, in the result’s units', () => {
  // Watt-hours up to a million kWh, rates up to ten yuan in ten-thousandths (electricity-bill).
  const kwh = (text) => parseDecimal(text, { places: 3, max: 1_000_000_000 });
  assert.equal(kwh('300'), 300_000);
  assert.equal(kwh('1000000'), 1_000_000_000);
  assert.equal(kwh('2000000'), undefined);
  const rate = (text) => parseDecimal(text, { places: 4, max: 100_000 });
  assert.equal(rate('0.4883'), 4883);
  assert.equal(rate('0.617'), 6170);
  assert.equal(rate('0.48831'), undefined);
  assert.equal(rate('11'), undefined);
});

test('scaled integers are written back as plain decimals with a dot', () => {
  assert.equal(decimalText(123_456_789, 2), '1234567.89');
  assert.equal(decimalText(5, 2), '0.05');
  assert.equal(decimalText(-1205, 2), '-12.05');
  assert.equal(decimalText(-123_405, 2), '-1234.05');
  assert.equal(decimalText(12_000, 2), '120.00');
  assert.equal(decimalText(4490, 0), '4490');
  assert.equal(decimalText(-1205, 3), '-1.205');
  assert.equal(decimalText(1250, 3), '1.250');
});

test('trailing zeros can go, down to a fewest number of decimals', () => {
  const zeros = (scaled, places, minPlaces) =>
    decimalText(scaled, places, { trim: 'zeros', minPlaces });
  assert.equal(zeros(6170, 4), '0.617');
  assert.equal(zeros(10_000, 4), '1');
  assert.equal(zeros(3_120_000, 3), '3120');
  assert.equal(zeros(12_500, 3), '12.5');
  // Thousandths shown with a currency's own decimals, extra ones kept rather than lost.
  assert.equal(zeros(10_990, 3, 2), '10.99');
  assert.equal(zeros(980_000, 3, 0), '980');
  assert.equal(zeros(980_500, 3, 0), '980.5');
  assert.equal(zeros(980_050, 3, 0), '980.05');
  assert.equal(zeros(1250, 3, 3), '1.250');
  assert.equal(zeros(1255, 3, 2), '1.255');
  for (const rate of [1, 500, 6542, 99_999]) {
    assert.equal(parseDecimal(zeros(rate, 4), { places: 4 }), rate);
  }
});

test('placeholders show the decimals', () => {
  assert.equal(decimalPlaceholder(0), '0');
  assert.equal(decimalPlaceholder(2), '0.00');
  assert.equal(decimalPlaceholder(3), '0.000');
});
