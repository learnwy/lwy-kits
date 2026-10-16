import assert from 'node:assert/strict';
import { test } from 'node:test';

const countries = ['AD', 'AE'];

test('pins how many countries the catalog holds today', () => {
  assert.equal(countries.length, 249);
});
