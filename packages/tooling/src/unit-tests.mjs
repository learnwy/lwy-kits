// Runs a static bundle's co-located unit tests (`src/**/*.test.ts`). Each test file is bundled by
// the caller's esbuild, so folder imports resolve the way the page bundle resolves them, then
// `node --test` runs the output. The bundles live under `node_modules/.cache/unit-tests`
// (ignored) and are rebuilt on every run. Dependency-free like the rest of this package: the
// caller passes its own esbuild, and its script owns the exit status:
//
//   process.exitCode = await runUnitTests({ project: fileURLToPath(new URL('..', import.meta.url)), esbuild });
import { spawnSync } from 'node:child_process';
import { readdirSync, rmSync } from 'node:fs';
import { join, relative } from 'node:path';

/**
 * Every `*.test.ts` file under `directory`, recursively, sorted.
 * @param {string} directory
 * @returns {string[]}
 */
export function unitTestFiles(directory) {
  return readdirSync(directory, { withFileTypes: true, recursive: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith('.test.ts'))
    .map((entry) => join(entry.parentPath, entry.name))
    .sort();
}

/**
 * @typedef {object} UnitTestOptions
 * @property {string} project The bundle's directory: tests are found under its `src/`.
 * @property {{ build: (options: object) => Promise<unknown> }} esbuild The caller's esbuild.
 * @property {string} [nodePath] The Node executable that runs the tests; default this process's.
 * @property {'inherit' | 'pipe'} [stdio] Where the test output goes; default `inherit`.
 */

/**
 * Bundles and runs the project's unit tests; resolves to `node --test`'s exit status (non-zero
 * when a test fails). Rejects when `src/` holds no unit test, so a misplaced suite cannot pass
 * by running nothing.
 * @param {UnitTestOptions} options
 * @returns {Promise<number>}
 */
export async function runUnitTests({
  project,
  esbuild,
  nodePath = process.execPath,
  stdio = 'inherit',
}) {
  const source = join(project, 'src');
  const outdir = join(project, 'node_modules/.cache/unit-tests');
  const entries = unitTestFiles(source);
  if (entries.length === 0) throw new Error(`No unit tests found under ${source}`);
  rmSync(outdir, { recursive: true, force: true });
  await esbuild.build({
    entryPoints: entries,
    outdir,
    outbase: source,
    outExtension: { '.js': '.mjs' },
    bundle: true,
    platform: 'node',
    format: 'esm',
    target: ['node22'],
    logLevel: 'warning',
  });
  const outputs = entries.map((entry) =>
    join(outdir, relative(source, entry).replace(/\.ts$/, '.mjs')),
  );
  // Run as its own suite even when called from inside a `node --test` run, whose context
  // variable would make the child report to that run and exit 0 on failure.
  const { NODE_TEST_CONTEXT: _outer, ...env } = process.env;
  const run = spawnSync(nodePath, ['--test', ...outputs], { cwd: project, stdio, env });
  return run.status ?? 1;
}
