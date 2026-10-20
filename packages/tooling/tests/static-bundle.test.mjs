import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  buildStaticBundle,
  classCandidates,
  oneReactPlugin,
  tailwindStylesheet,
} from '@learnwy/tooling/static-bundle';
import { compile } from 'tailwindcss';

// The workspace root resolves `tailwindcss` (a dev dependency here), as a bundle's own directory
// does for its build; the fixture holds the sources, the entry stylesheet, and the shell.
const project = fileURLToPath(new URL('../../../', import.meta.url));
const fixture = fileURLToPath(new URL('./fixtures/static-bundle/', import.meta.url));
const dir = await mkdtemp(join(tmpdir(), 'lwy-tooling-static-'));
after(() => rm(dir, { recursive: true, force: true }));

/** An esbuild stand-in that records its options and returns one script. */
function fakeEsbuild() {
  const calls = [];
  return {
    calls,
    build: async (options) => {
      calls.push(options);
      return { outputFiles: [{ path: '/out/reader.js', text: 'boot()' }] };
    },
  };
}

test('class candidates split source text on quotes, whitespace, and code punctuation', () => {
  assert.deepEqual(classCandidates('<div className="flex gap-2">{a}</div>'), [
    'div',
    'className',
    'flex',
    'gap-2',
    'a',
    '/div',
  ]);
  assert.deepEqual(classCandidates(''), []);
});

test('an arbitrary value with commas stays one class candidate', () => {
  const grid = 'lg:[grid-template-columns:repeat(auto-fill,minmax(min(100%,12rem),1fr))]';
  assert.ok(classCandidates(`<div className="grid ${grid}" />`).includes(grid));
  assert.ok(
    classCandidates("className='shadow-[0_1px_2px_rgb(0,0,0,0.2)]'").includes(
      'shadow-[0_1px_2px_rgb(0,0,0,0.2)]',
    ),
  );
});

test('the stylesheet holds the scanned utilities and the entry imports, nothing unscanned', async () => {
  const css = await tailwindStylesheet({
    compile,
    entryCss: join(fixture, 'src/styles.css'),
    scan: [join(fixture, 'src')],
    project,
  });
  assert.match(css, /\.tracking-\\\[0\\\.37em\\\]\s*\{[^}]*letter-spacing: 0\.37em;/);
  assert.match(css, /\.grid-cols-\\\[7rem_1fr\\\]/);
  assert.match(css, /\.fixture-own\s*\{\s*color: teal;/);
  assert.doesNotMatch(css, /\.tracking-\\\[0\\\.5em\\\]/);
});

test('every page is one inlined file: compiled styles, one React, UTF-8, the targets', async () => {
  const esbuild = fakeEsbuild();
  const written = await buildStaticBundle({
    project,
    esbuild,
    compile,
    pages: [
      {
        output: 'one.html',
        entry: join(fixture, 'src/view.ts'),
        shell: join(fixture, 'shell.html'),
      },
      {
        output: 'two.html',
        entry: join(fixture, 'src/view.ts'),
        shell: join(fixture, 'shell.html'),
      },
    ],
    stylesheet: join(fixture, 'src/styles.css'),
    sources: [join(fixture, 'src')],
    kits: [],
    outDir: dir,
  });
  assert.deepEqual(written, [join(dir, 'one.html'), join(dir, 'two.html')]);
  const html = await readFile(written[0], 'utf8');
  assert.match(html, /<style>[^<]*letter-spacing: 0\.37em;[^<]*<\/style>/);
  assert.match(html, /<script>boot\(\)<\/script>/);
  assert.equal(esbuild.calls.length, 2);
  const [options] = esbuild.calls;
  assert.equal(options.charset, 'utf8');
  assert.deepEqual(options.target, ['safari17']);
  assert.deepEqual(
    options.plugins.map((plugin) => plugin.name),
    ['one-react'],
  );
});

test('one React: react imports resolve from the bundle, once, in production mode', async () => {
  const resolved = [];
  let onResolve;
  const build = {
    initialOptions: { define: { DEBUG: 'false' } },
    onResolve: (_filter, callback) => {
      onResolve = callback;
    },
    resolve: async (path, options) => {
      resolved.push({ path, ...options });
      return { path: `/bundle/node_modules/${path}` };
    },
  };
  oneReactPlugin('/bundle').setup(build);
  assert.deepEqual(build.initialOptions.define, {
    DEBUG: 'false',
    'process.env.NODE_ENV': '"production"',
  });
  await onResolve({ path: 'react-dom/client', kind: 'import-statement' });
  assert.deepEqual(resolved, [
    {
      path: 'react-dom/client',
      kind: 'import-statement',
      resolveDir: '/bundle',
      pluginData: { oneReact: true },
    },
  ]);
  // The plugin's own nested resolve is left to esbuild, so it never loops.
  assert.equal(onResolve({ path: 'react', pluginData: { oneReact: true } }), undefined);
});
