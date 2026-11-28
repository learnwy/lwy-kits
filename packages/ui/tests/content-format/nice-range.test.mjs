import assert from 'node:assert/strict';
import { test } from 'node:test';
import { load } from '#tests/support/dom.mjs';

// niceRange: the value axis two pages rounded by hand — rent-vs-buy's net costs around zero (a
// derived round step) and bmi-tdee's weights around a healthy band (a fixed step, a step of room,
// never below 0). Their cases are copied in as characterization.
const { niceRange, linearTicks } = await load('/src/components/chart/chart.scale.ts');

test('a derived step: both ends round outward and zero stays in view (rent-vs-buy)', () => {
  assert.deepEqual(niceRange([0, -12_000, 35_000, 80_000]), {
    min: -20_000,
    max: 80_000,
    ticks: [-20_000, 0, 20_000, 40_000, 60_000, 80_000],
  });
  const gains = niceRange([0, 1_234, 4_321]);
  assert.equal(gains.min, 0);
  assert.equal(gains.max, 5_000);
  assert.deepEqual(gains.ticks, linearTicks(0, 5_000, 5));
  // A flat line still gets an axis one step tall.
  assert.deepEqual(niceRange([0, 0]), { min: 0, max: 0.2, ticks: linearTicks(0, 0.2) });
});

test('a fixed step with a step of room on each side, held at the floor (bmi-tdee)', () => {
  const weight = niceRange([53.5, 69.1, 72, 70], { step: 5, pad: 1, floor: 0 });
  assert.equal(weight.min, 45);
  assert.equal(weight.max, 80);
  const bmi = niceRange([18.5, 23.9, 24.9], { step: 2, pad: 1, floor: 0 });
  assert.equal(bmi.min, 16);
  assert.equal(bmi.max, 28);
  // The ticks are the ones LineChart would draw for those bounds.
  assert.deepEqual(bmi.ticks, linearTicks(16, 28));
  assert.equal(niceRange([3, 4], { step: 5, pad: 1, floor: 0 }).min, 0);
});

test('values that are not finite are left out, and no value at all is an axis at 0', () => {
  assert.deepEqual(niceRange([Number.NaN, 7, Number.POSITIVE_INFINITY], { step: 5 }), {
    min: 5,
    max: 10,
    ticks: linearTicks(5, 10),
  });
  assert.deepEqual(niceRange([]), niceRange([0, 0]));
});
