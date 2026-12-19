// The files in this repository that lwy-design's generators own, and how to render them. The
// generators live in the sibling checkout `../design` (the composition mounts both under `libs/`):
// `lwy-design-gen` renders the tokens and icons, `lwy-wire-gen` the wire contracts and their
// decode fixtures (Rust types are the single source).
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = fileURLToPath(new URL('..', import.meta.url));
const manifest = join(root, '../design/Cargo.toml');

/** `[generator binary, output, path relative to this repository]` for every generated file. */
export const designOutputs = [
  ['lwy-design-gen', 'css', 'packages/presentation/src/tokens.css'],
  ['lwy-design-gen', 'icons-ts', 'packages/ui/src/components/icon/icons.ts'],
  ['lwy-design-gen', 'icons-glyphs', 'packages/ui/src/components/icon/glyphs.ts'],
  ['lwy-design-gen', 'countries-ts', 'packages/presentation/src/countries.generated.ts'],
  ['lwy-wire-gen', 'daemon-ts', 'packages/host/src/daemon-wire.generated.ts'],
  ['lwy-wire-gen', 'host-ts', 'packages/host/src/host-wire.generated.ts'],
  ['lwy-wire-gen', 'daemon-fixtures', 'packages/host/tests/fixtures/daemon-wire.json'],
  ['lwy-wire-gen', 'host-fixtures', 'packages/host/tests/fixtures/host-wire.json'],
  ['lwy-wire-gen', 'records-ts', 'packages/host/src/records-wire.generated.ts'],
  ['lwy-wire-gen', 'records-fixtures', 'packages/host/tests/fixtures/records-wire.json'],
];

/** Runs `<bin> <output> <path>`; the generator rewrites the file only when it differs. */
export function writeDesignOutput(bin, output, path) {
  return execFileSync(
    'cargo',
    ['run', '--quiet', '--manifest-path', manifest, '--bin', bin, '--', output, path],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] },
  );
}

/** A fresh render of one output, without touching the committed file. */
export function renderDesignOutput(bin, output) {
  const dir = mkdtempSync(join(tmpdir(), 'lwy-web-design-'));
  try {
    const path = join(dir, 'out');
    writeDesignOutput(bin, output, path);
    return readFileSync(path, 'utf8');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
