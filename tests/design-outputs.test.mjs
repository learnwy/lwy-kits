import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { designOutputs, renderDesignOutput, root } from '../scripts/design-outputs.mjs';

// tokens.css and the icon tables are lwy-design-gen output; their bytes belong to the generator
// in ../design, and each committed copy must equal a fresh render (`pnpm run generate`).
for (const [output, path] of designOutputs) {
  test(`${path} equals a fresh \`lwy-design-gen ${output}\` render`, () => {
    const committed = readFileSync(join(root, path), 'utf8');
    assert.ok(
      committed === renderDesignOutput(output),
      `${path} is stale; run \`pnpm run generate\``,
    );
  });
}
