#!/usr/bin/env node
// Path-driven incremental gate for lwy-kits (L0 standards < L1a design < L1b {rust, web, apple}).
// Routes changed files to the minimal required language lanes, cascading downward-to-upward when
// lower foundation layers (`standards/`, `design/`, `layers.toml`) change.
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const rawArgs = process.argv.slice(2);
const dryRun = rawArgs.includes('--dry-run');
const baseIdx = rawArgs.indexOf('--base');
const baseRef = baseIdx >= 0 ? rawArgs[baseIdx + 1] : null;
const filesIdx = rawArgs.indexOf('--files');
const explicitFiles = filesIdx >= 0 ? rawArgs[filesIdx + 1].split(',').filter(Boolean) : null;

const root = resolve('.');

function gitLines(args) {
  try {
    const out = execFileSync('git', args, { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
    return out.split('\n').map((s) => s.trim()).filter(Boolean);
  } catch {
    return [];
  }
}

export function collectChangedFiles() {
  if (explicitFiles) return explicitFiles;
  const set = new Set();
  if (baseRef) {
    for (const f of gitLines(['diff', '--name-only', `${baseRef}...HEAD`])) set.add(f);
  } else {
    for (const f of gitLines(['diff', '--name-only', 'HEAD'])) set.add(f);
    for (const f of gitLines(['diff', '--cached', '--name-only'])) set.add(f);
    for (const f of gitLines(['ls-files', '--others', '--exclude-standard'])) set.add(f);
    if (set.size === 0) {
      for (const f of gitLines(['diff-tree', '--no-commit-id', '--name-only', '-r', 'HEAD'])) set.add(f);
    }
  }
  return [...set].sort();
}

export function selectLanes(files, platform = process.platform) {
  const lanes = new Set();
  for (const file of files) {
    if (file.startsWith('standards/') || file === 'layers.toml' || file === 'Makefile') {
      lanes.add('standards');
      lanes.add('design');
      lanes.add('rust');
      lanes.add('web');
      if (platform === 'darwin') lanes.add('apple');
    } else if (file.startsWith('design/')) {
      lanes.add('design');
      lanes.add('rust');
      lanes.add('web');
      if (platform === 'darwin') lanes.add('apple');
    } else if (file.startsWith('rust/')) {
      lanes.add('rust');
    } else if (file.startsWith('web/')) {
      lanes.add('web');
    } else if (file.startsWith('apple/')) {
      if (platform === 'darwin') lanes.add('apple');
    }
  }
  const order = ['standards', 'design', 'rust', 'web', 'apple'];
  return order.filter((lane) => lanes.has(lane));
}

function runMakeTarget(target) {
  const res = spawnSync('make', [target], { cwd: root, stdio: 'inherit' });
  if (res.status !== 0) {
    process.exit(res.status ?? 1);
  }
}

const files = collectChangedFiles();
const lanes = selectLanes(files);
const targets = lanes.map((l) => `${l}-check`);

if (dryRun) {
  process.stdout.write(`${JSON.stringify({ changed_files: files, lanes, targets }, null, 2)}\n`);
  process.exit(0);
}

if (targets.length === 0) {
  process.stdout.write('affected-gate: no code lanes affected (docs/meta only); skipping.\n');
  process.exit(0);
}

process.stdout.write(`affected-gate: running lanes [${lanes.join(', ')}] for ${files.length} changed file(s)\n`);
for (const target of targets) {
  runMakeTarget(target);
}

const sha = gitLines(['rev-parse', 'HEAD'])[0] ?? 'unknown';
const dirty = gitLines(['status', '--porcelain']).length > 0;
const receiptDir = join(root, '.runtime', 'gate-receipts');
mkdirSync(receiptDir, { recursive: true });
const receipt = {
  schema_version: 1,
  surface: 'lwy_kits_affected_gate',
  gate: 'gate-affected',
  verdict: 'pass',
  repo_head_sha: sha,
  tree_dirty: dirty,
  checks: targets,
  recorded_at: new Date().toISOString(),
};
writeFileSync(join(receiptDir, `${sha}.json`), `${JSON.stringify(receipt, null, 2)}\n`);
writeFileSync(join(receiptDir, 'latest.json'), `${JSON.stringify(receipt, null, 2)}\n`);
process.stdout.write(`affected-gate: pass (${targets.join(', ')}) receipt=${sha.slice(0, 12)}\n`);
