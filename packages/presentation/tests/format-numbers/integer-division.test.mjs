// Exact integer division. The cases were the pages' own (discount-calc, electricity-bill,
// time-sum, pace-calc, income-tax, bill-split), copied here when their helpers moved into the kit.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { allocate, divideHalfUp } from '@learnwy/presentation';

test('a quotient rounds halves away from zero', () => {
  assert.equal(divideHalfUp(5, 2), 3);
  assert.equal(divideHalfUp(4, 2), 2);
  assert.equal(divideHalfUp(4, 3), 1);
  assert.equal(divideHalfUp(1499, 1000), 1);
  assert.equal(divideHalfUp(1500, 1000), 2);
  assert.equal(divideHalfUp(0, 7), 0);
  assert.equal(divideHalfUp(-5, 2), -3);
  assert.equal(divideHalfUp(-4, 3), -1);
  assert.ok(Object.is(divideHalfUp(-1, 3), 0), 'no negative zero');
  // 50 kWh at 0.7883 yuan is 39.415 yuan: 394 150 000 units of 1/10 000 000 yuan per fen.
  assert.equal(divideHalfUp(50_000 * 7883, 100_000), 3942);
});

test('a bigint quotient stays exact at any size', () => {
  // 30 minutes at 0.01 an hour is half a cent: up, and down for a negative total.
  assert.equal(divideHalfUp(1800n, 3600n), 1n);
  assert.equal(divideHalfUp(-1800n, 3600n), -1n);
  assert.equal(divideHalfUp(1200n * 10n, 3600n), 3n);
  assert.equal(divideHalfUp(0n, 3600n), 0n);
  const big = 2n ** 70n;
  assert.equal(divideHalfUp(big * 3n + 1n, 2n), (big * 3n) / 2n + 1n);
});

test('a total is shared in proportion, to the unit, by the largest remainder', () => {
  assert.deepEqual(allocate(4000, [20000, 15000]), [2286, 1714]);
  assert.deepEqual(allocate(1000, [1, 2]), [333, 667]);
  // Ties go to the earlier weight.
  assert.deepEqual(allocate(1, [1, 1, 1]), [1, 0, 0]);
  assert.deepEqual(allocate(2, [1, 1, 1]), [1, 1, 0]);
  assert.deepEqual(allocate(10, [0, 5]), [0, 10]);
  assert.deepEqual(allocate(0, [3, 4]), [0, 0]);
  assert.deepEqual(allocate(7, [0, 0]), [0, 0]);
});

test('large totals stay exact where the float product would not', () => {
  const total = 9_000_000_000_000;
  const parts = allocate(total, [3_000_000_007, 5_000_000_011, 1]);
  assert.equal(
    parts.reduce((a, b) => a + b, 0),
    total,
  );
  assert.ok(parts.every(Number.isSafeInteger));
});
