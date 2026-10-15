import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { designOutputs, renderDesignOutput, root } from '../scripts/design-outputs.mjs';

// tokens.css, the icon tables, and the wire contracts are lwy-design output; their bytes belong
// to the generators in ../design, and each committed copy must equal a fresh render
// (`pnpm run generate`).
for (const [bin, output, path] of designOutputs) {
  test(`${path} equals a fresh \`${bin} ${output}\` render`, () => {
    const committed = readFileSync(join(root, path), 'utf8');
    assert.ok(
      committed === renderDesignOutput(bin, output),
      `${path} is stale; run \`pnpm run generate\``,
    );
  });
}
