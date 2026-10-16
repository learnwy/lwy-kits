import assert from 'node:assert/strict';
import { test } from 'node:test';

const icons = new Map([['install', 'shippingbox']]);

test('pins how many icons the registry holds today, expected value first', () => {
  assert.strictEqual(55, icons.size);
});
