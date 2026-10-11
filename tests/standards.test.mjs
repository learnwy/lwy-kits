import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

// The editor settings come from lwy-standards (mounted next to this repository); the copy at
// the repository root must stay equal to the library file.
const root = fileURLToPath(new URL('..', import.meta.url));

test('.editorconfig equals lwy-standards editorconfig/.editorconfig', () => {
  assert.equal(
    readFileSync(join(root, '.editorconfig'), 'utf8'),
    readFileSync(join(root, '../standards/editorconfig/.editorconfig'), 'utf8'),
    '.editorconfig drifted from libs/standards; copy the library file',
  );
});
