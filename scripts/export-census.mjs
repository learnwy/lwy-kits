#!/usr/bin/env node
// Reports exported symbols of @learnwy/presentation, @learnwy/host, and @learnwy/ui against
// consumer imports in sibling product workspaces (lwy/web, self/web) so unused exports can be
// deprecated deliberately instead of accreting unchecked.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const defaultConsumers = [
  join(root, '../../lwy/web/apps/lwy/src'),
  join(root, '../../self/web'),
  join(root, '../../.worktree/lwy/web/apps/lwy/src'),
  join(root, '../../.worktree/self/web'),
].filter((dir) => existsSync(dir));

function walk(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    if (entry.name === 'node_modules' || entry.name === 'dist' || entry.name.startsWith('.')) {
      return [];
    }
    const full = join(dir, entry.name);
    if (entry.isDirectory()) return walk(full);
    return /\.(?:ts|tsx|mjs)$/.test(entry.name) ? [full] : [];
  });
}

function collectDeclaredExports(packageName) {
  const dtsRoot = join(root, 'packages', packageName, 'dist/types');
  if (!existsSync(dtsRoot)) return [];
  const names = new Set();
  for (const file of walk(dtsRoot)) {
    const text = readFileSync(file, 'utf8');
    for (const m of text.matchAll(
      /export\s+(?:declare\s+)?(?:function|const|class|type|interface|enum)\s+([A-Za-z0-9_]+)/g,
    )) {
      names.add(m[1]);
    }
    for (const m of text.matchAll(/export\s+(?:type\s+)?\{([^}]+)\}/g)) {
      for (const part of m[1].split(',')) {
        const clean = part
          .trim()
          .replace(/^type\s+/, '')
          .split(/\s+as\s+/)
          .pop()
          ?.trim();
        if (clean && /^[A-Za-z0-9_]+$/.test(clean)) names.add(clean);
      }
    }
  }
  return [...names].sort();
}

const consumerDirs = process.argv.slice(2).length > 0 ? process.argv.slice(2) : defaultConsumers;
const corpus = consumerDirs
  .flatMap((dir) => walk(dir))
  .map((file) => readFileSync(file, 'utf8'))
  .join('\n');

const report = {};
for (const pkg of ['presentation', 'host', 'ui']) {
  const declared = collectDeclaredExports(pkg);
  const used = declared.filter((symbol) => new RegExp(`\\b${symbol}\\b`).test(corpus));
  const unused = declared.filter((symbol) => !used.includes(symbol));
  report[`@learnwy/${pkg}`] = {
    declared: declared.length,
    used: used.length,
    unusedCount: unused.length,
    unused,
  };
}
process.stdout.write(`${JSON.stringify({ consumerDirs, packages: report }, null, 2)}\n`);
