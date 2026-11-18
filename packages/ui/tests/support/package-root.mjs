// Resolve a test-relative path from the package root instead of from the test
// file's own depth, so test files can be grouped into subfolders without
// changing fixed-depth `new URL('../...', import.meta.url)` references.
//
// Walk up from the importing file to the nearest package.json; every specifier
// is interpreted against that package directory. Cross-package fixtures (e.g.
// ../../host/tests/fixtures/x) are resolved from the workspace packages root.
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join, resolve } from 'node:path';

function packageRoot(importMetaUrl) {
  let dir = dirname(fileURLToPath(importMetaUrl));
  while (!existsSync(join(dir, 'package.json'))) {
    const parent = dirname(dir);
    if (parent === dir) throw new Error('no package.json found above test');
    dir = parent;
  }
  return dir;
}

function workspacePackagesRoot(importMetaUrl) {
  // <workspace>/packages/<pkg>/... -> <workspace>/packages
  const root = packageRoot(importMetaUrl);
  return join(root, '..');
}

/** A file: URL for a path relative to the importing test's package root. */
export function packageUrl(specifier, importMetaUrl) {
  return new URL(`file://${resolve(packageRoot(importMetaUrl), specifier)}`);
}

/** An absolute filesystem path relative to the importing test's package root. */
export function packagePath(specifier, importMetaUrl) {
  return fileURLToPath(packageUrl(specifier, importMetaUrl));
}

/** An absolute path under another package in the same workspace packages root. */
export function siblingPackagePath(packageName, specifier, importMetaUrl) {
  return resolve(workspacePackagesRoot(importMetaUrl), packageName, specifier);
}

/**
 * An absolute path under a repository mounted as a sibling of this workspace
 * repo (e.g. the shared `design` library), found by walking up until that
 * sibling directory exists. Depth-independent, so test files may be subfoldered.
 */
export function repoSiblingPath(repoName, specifier, importMetaUrl) {
  let dir = packageRoot(importMetaUrl);
  for (;;) {
    const candidate = join(dir, repoName);
    if (existsSync(candidate)) return resolve(candidate, specifier);
    const parent = dirname(dir);
    if (parent === dir) throw new Error(`sibling repo ${repoName} not found`);
    dir = parent;
  }
}
