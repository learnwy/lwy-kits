import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import {
  bundleReader,
  fillReaderShell,
  inlineJson,
  inlineScript,
  inlineStyle,
} from '@learnwy/tooling/reader';

const dir = await mkdtemp(join(tmpdir(), 'lwy-tooling-reader-'));
after(() => rm(dir, { recursive: true, force: true }));

const shell =
  '<head><style>/* READER_STYLES */</style></head><body>' +
  '<script id="data" type="application/json">/* READER_DATA */</script>' +
  '<script>/* READER_SCRIPT */</script></body>';

/** An esbuild stand-in that records its options and returns fixed outputs. */
function fakeEsbuild(outputFiles) {
  const calls = [];
  return {
    calls,
    build: async (options) => {
      calls.push(options);
      return { outputFiles };
    },
  };
}

test('inlined text cannot close its element and JSON carries no markup or line separators', () => {
  assert.equal(inlineScript('a("</script>")</SCRIPT'), 'a("<\\/script>")<\\/script');
  assert.equal(inlineStyle('x{}</style>'), 'x{}<\\/style>');
  // U+2028 and U+2029 are valid in JSON but end a line in older JavaScript parsers.
  const separators = String.fromCharCode(0x2028, 0x2029);
  assert.equal(inlineJson({ text: `<b>${separators}` }), '{"text":"\\u003cb>\\u2028\\u2029"}');
});

test('slots are filled once, script last, and a missing slot is an error', () => {
  const html = fillReaderShell(shell, {
    styles: 'b{}',
    data: '[1]',
    script: 'run("/* READER_DATA */")',
  });
  assert.equal(
    html,
    '<head><style>b{}</style></head><body>' +
      '<script id="data" type="application/json">[1]</script>' +
      '<script>run("/* READER_DATA */")</script></body>',
  );
  assert.equal(
    fillReaderShell('$/* READER_STYLES */ /* READER_SCRIPT */', { styles: '$&', script: '' }),
    '$$& ',
  );
  assert.throws(
    () => fillReaderShell('<style>/* READER_STYLES */</style>', { styles: '', script: '' }),
    /READER_SCRIPT/,
  );
  assert.throws(
    () =>
      fillReaderShell('/* READER_STYLES */ /* READER_SCRIPT */', {
        styles: '',
        script: '',
        data: '1',
      }),
    /READER_DATA/,
  );
});

test('a reader bundle inlines the given stylesheets first, then imported CSS, data, and script', async () => {
  const shellPath = join(dir, 'shell.html');
  const tokens = join(dir, 'tokens.css');
  const own = join(dir, 'own.css');
  await writeFile(shellPath, shell);
  await writeFile(tokens, ':root{--bg:#fff}');
  await writeFile(own, 'body{margin:0}');
  const esbuild = fakeEsbuild([
    { path: '/out/reader.js', text: 'boot()' },
    { path: '/out/reader.css', text: '.imported{}' },
  ]);
  const output = join(dir, 'nested', 'index.html');
  const html = await bundleReader({
    esbuild,
    entry: '/src/main.ts',
    shell: shellPath,
    output,
    styles: [tokens, own],
    data: [{ path: 'README.md' }],
  });
  assert.equal(await readFile(output, 'utf8'), html);
  assert.equal(
    html,
    '<head><style>:root{--bg:#fff}\nbody{margin:0}\n.imported{}</style></head><body>' +
      '<script id="data" type="application/json">[{"path":"README.md"}]</script>' +
      '<script>boot()</script></body>',
  );
  const [options] = esbuild.calls;
  assert.deepEqual(options.entryPoints, ['/src/main.ts']);
  assert.equal(options.format, 'iife');
  assert.equal(options.write, false);
  assert.equal(options.minify, true);
  assert.deepEqual(options.target, ['safari17']);
  assert.equal(options.charset, 'ascii');
});

test('a bundle without exactly one script is rejected', async () => {
  const shellPath = join(dir, 'empty-shell.html');
  await writeFile(shellPath, shell);
  await assert.rejects(
    bundleReader({
      esbuild: fakeEsbuild([]),
      entry: '/src/main.ts',
      shell: shellPath,
      output: join(dir, 'never.html'),
    }),
    /exactly one script/,
  );
});
