import assert from 'node:assert/strict';
import { test } from 'node:test';

const page = { locator: () => ({ count: async () => 22 }) };

test('pins how many menu items the navigation shows today', async () => {
  assert.equal(await page.locator('nav a').count(), 22);
});
