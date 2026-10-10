// The files in this repository that lwy-design's generator owns, and how to render them. The
// generator lives in the sibling checkout `../design` (the composition mounts both under `libs/`).
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = fileURLToPath(new URL('..', import.meta.url));
const manifest = join(root, '../design/Cargo.toml');

/** `[lwy-design-gen output, path relative to this repository]` for every generated file. */
export const designOutputs = [
  ['css', 'packages/presentation/src/tokens.css'],
  ['icons-ts', 'packages/ui/src/components/icon/icons.ts'],
  ['icons-lucide', 'packages/ui/src/components/icon/lucide-icons.ts'],
];

/** Runs `lwy-design-gen <output> <path>`; the generator rewrites the file only when it differs. */
export function writeDesignOutput(output, path) {
  return execFileSync(
    'cargo',
    ['run', '--quiet', '--manifest-path', manifest, '--bin', 'lwy-design-gen', '--', output, path],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] },
  );
}

/** A fresh render of one output, without touching the committed file. */
export function renderDesignOutput(output) {
  const dir = mkdtempSync(join(tmpdir(), 'lwy-web-design-'));
  try {
    const path = join(dir, 'out');
    writeDesignOutput(output, path);
    return readFileSync(path, 'utf8');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
