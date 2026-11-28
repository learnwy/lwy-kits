import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { test } from 'node:test';
import { packagePath } from '#tests/support/package-root.mjs';

// `@learnwy/ui/standalone` is for a page that never runs in an lwy host. Its module graph, type-only
// imports included (an app type-checks them too), must reach neither @learnwy/host nor the kit's
// host- or daemon-bound modules. The walk follows the package's own `imports` map and relative
// specifiers; every bare specifier is a dependency it records.

const root = packagePath('.', import.meta.url);
const { imports } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));

const HOST_BOUND = [
  'src/components/boundary-picker/',
  'src/components/copy-button/',
  'src/components/extension-root/',
  'src/components/host-store-provider/',
  'src/components/resource-status/',
  'src/components/sidebar/',
  'src/effects/',
  'src/hooks/use-api/',
  'src/hooks/use-boundaries/',
  'src/hooks/use-mutation/',
  'src/hooks/use-resource/',
];

const SPECIFIER = /(?:\bfrom\s*|\bimport\s*\(?\s*)['"]([^'"]+)['"]/g;

/** The file a specifier names, or `undefined` for a bare (package) specifier. */
function resolve(specifier, from) {
  if (specifier.startsWith('#ui/')) {
    const exact = imports[specifier];
    if (exact) return join(root, exact);
    return join(root, imports['#ui/*'].replace('*', specifier.slice('#ui/'.length)));
  }
  if (!specifier.startsWith('.')) return undefined;
  const base = join(from, '..', specifier);
  for (const candidate of [base, `${base}.ts`, `${base}.tsx`, join(base, 'index.ts')]) {
    if (existsSync(candidate) && !candidate.endsWith('/') && /\.(tsx?|css|json)$/.test(candidate))
      return candidate;
  }
  throw new Error(`${relative(root, from)}: cannot resolve ${specifier}`);
}

/** Every kit file and every package the graph from `entry` reaches. */
function walk(entry) {
  const files = new Set();
  const packages = new Set();
  const pending = [join(root, entry)];
  while (pending.length > 0) {
    const file = pending.pop();
    if (files.has(file)) continue;
    files.add(file);
    if (!/\.tsx?$/.test(file)) continue;
    for (const [, specifier] of readFileSync(file, 'utf8').matchAll(SPECIFIER)) {
      const target = resolve(specifier, file);
      if (target) pending.push(target);
      else packages.add(specifier);
    }
  }
  return { files: [...files].map((file) => relative(root, file)), packages: [...packages] };
}

test('the standalone entry reaches neither @learnwy/host nor a host- or daemon-bound module', () => {
  const { files, packages } = walk('src/standalone.ts');
  assert.deepEqual(
    packages.filter((name) => name.startsWith('@learnwy/host')),
    [],
  );
  assert.deepEqual(
    files.filter((file) => HOST_BOUND.some((prefix) => file.startsWith(prefix))),
    [],
  );
  // The walk really followed the graph: the components it re-exports pull in their own modules.
  assert.ok(files.includes('src/hooks/use-local-storage/storage-keys.ts'));
});

test('the full entry still reaches the host, so the walk can tell them apart', () => {
  const { files, packages } = walk('src/index.ts');
  assert.ok(packages.includes('@learnwy/host'));
  assert.ok(files.includes('src/components/host-store-provider/host-store-provider.tsx'));
});
