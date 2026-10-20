import assert from 'node:assert/strict';
import { copyFile, mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join, relative } from 'node:path';
import { after, test } from 'node:test';
import { runUnitTests, unitTestFiles } from '@learnwy/tooling/unit-tests';

const root = await mkdtemp(join(tmpdir(), 'lwy-tooling-unit-'));
after(() => rm(root, { recursive: true, force: true }));

/** A bundle directory whose `src/` holds the given files (path → text). */
async function project(name, files) {
  const dir = join(root, name);
  for (const [path, text] of Object.entries(files)) {
    await mkdir(dirname(join(dir, path)), { recursive: true });
    await writeFile(join(dir, path), text);
  }
  return dir;
}

/**
 * An esbuild stand-in: the test sources here are plain JavaScript, so "bundling" copies each entry
 * to where esbuild would write it, and the options are recorded.
 */
function copyingEsbuild() {
  const calls = [];
  return {
    calls,
    build: async (options) => {
      calls.push(options);
      for (const entry of options.entryPoints) {
        const out = join(options.outdir, relative(options.outbase, entry)).replace(/\.ts$/, '.mjs');
        await mkdir(dirname(out), { recursive: true });
        await copyFile(entry, out);
      }
    },
  };
}

const passing = "import test from 'node:test';\ntest('passes', () => {});\n";
const failing =
  "import assert from 'node:assert';\nimport test from 'node:test';\ntest('fails', () => assert.fail('no'));\n";

test('test files are found recursively under src, sorted, and only *.test.ts', async () => {
  const dir = await project('find', {
    'src/b/b.test.ts': passing,
    'src/a.test.ts': passing,
    'src/a.ts': 'export {};\n',
    'src/c/c.test.tsx': passing,
  });
  assert.deepEqual(
    unitTestFiles(join(dir, 'src')).map((path) => relative(dir, path)),
    ['src/a.test.ts', 'src/b/b.test.ts'],
  );
});

test('passing tests bundle for Node under node_modules/.cache and exit 0', async () => {
  const dir = await project('pass', { 'src/one/one.test.ts': passing, 'src/two.test.ts': passing });
  const esbuild = copyingEsbuild();
  assert.equal(await runUnitTests({ project: dir, esbuild, stdio: 'pipe' }), 0);
  const [options] = esbuild.calls;
  assert.equal(options.outdir, join(dir, 'node_modules/.cache/unit-tests'));
  assert.deepEqual(
    [options.platform, options.format, options.bundle, options.outExtension['.js']],
    ['node', 'esm', true, '.mjs'],
  );
});

test('a failing test makes the run fail', async () => {
  const dir = await project('fail', { 'src/ok.test.ts': passing, 'src/bad.test.ts': failing });
  assert.notEqual(
    await runUnitTests({ project: dir, esbuild: copyingEsbuild(), stdio: 'pipe' }),
    0,
  );
});

test('a project without unit tests is refused rather than passing by running nothing', async () => {
  const dir = await project('empty', { 'src/main.ts': 'export {};\n' });
  await assert.rejects(runUnitTests({ project: dir, esbuild: copyingEsbuild() }), /No unit tests/);
});
