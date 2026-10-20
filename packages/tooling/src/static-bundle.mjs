// Builder for a static extension page that renders @learnwy/ui without Vite: one self-contained HTML
// file per page (script and styles inlined; no network resource). The kit is styled by Tailwind,
// so the stylesheet is compiled with Tailwind's own `compile` API over the class candidates found
// in the bundle's sources and the kit's, then the reader bundler inlines it with the entry.
// Dependency-free like the rest of this package: the caller passes its own esbuild and
// `tailwindcss`'s `compile`, so nothing here resolves a second copy of either.
import { mkdir, readdir, readFile, realpath, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { bundleReader } from './reader.mjs';

/**
 * Text that can name a Tailwind class: split on whitespace, quotes, and code punctuation. A comma
 * does not split: an arbitrary value such as `[grid-template-columns:repeat(2,minmax(0,1fr))]`
 * holds commas, and splitting there dropped the class from a static bundle's stylesheet.
 */
const CANDIDATE = /[^\s"'`<>{};=]+/g;

/**
 * Every class candidate in `text`. Over-inclusive on purpose: Tailwind ignores a token that is not
 * a utility, and a missed one would silently drop a style.
 * @param {string} text
 * @returns {string[]}
 */
export function classCandidates(text) {
  return text.match(CANDIDATE) ?? [];
}

/**
 * Every `.ts`/`.tsx` file under `directory`, recursively, sorted.
 * @param {string} directory
 * @returns {Promise<string[]>}
 */
export async function scriptSources(directory) {
  const entries = await readdir(directory, { withFileTypes: true, recursive: true });
  return entries
    .filter((entry) => entry.isFile() && /\.tsx?$/.test(entry.name))
    .map((entry) => join(entry.parentPath, entry.name))
    .sort();
}

/**
 * A Tailwind `loadStylesheet` that resolves an `@import` the way Node resolves a module from the
 * importing sheet's directory, with `tailwindcss` itself resolved from `project`.
 * @param {string} project Directory whose `package.json` resolves `tailwindcss`.
 */
export function stylesheetLoader(project) {
  const fromProject = createRequire(join(project, 'package.json'));
  return async (/** @type {string} */ id, /** @type {string} */ base) => {
    let path;
    if (id.startsWith('.')) path = resolve(base, id);
    else if (id === 'tailwindcss') path = fromProject.resolve('tailwindcss/index.css');
    else path = createRequire(join(base, 'noop.js')).resolve(id);
    return { path, base: dirname(path), content: await readFile(path, 'utf8') };
  };
}

/**
 * @typedef {(css: string, options: { base: string, loadStylesheet: Function }) =>
 *   Promise<{ build: (candidates: string[]) => string }>} TailwindCompile
 *   `compile` from the caller's installed `tailwindcss`.
 */

/**
 * The Tailwind stylesheet for every class candidate in the `.ts`/`.tsx` files under `scan`.
 * @param {object} options
 * @param {TailwindCompile} options.compile
 * @param {string} options.entryCss Absolute path of the Tailwind entry stylesheet.
 * @param {string[]} options.scan Absolute directories whose sources name classes.
 * @param {string} options.project Directory that resolves `tailwindcss` and package imports.
 * @returns {Promise<string>}
 */
export async function tailwindStylesheet({ compile, entryCss, scan, project }) {
  const candidates = new Set();
  for (const directory of scan) {
    for (const file of await scriptSources(directory)) {
      for (const token of classCandidates(await readFile(file, 'utf8'))) candidates.add(token);
    }
  }
  const compiler = await compile(await readFile(entryCss, 'utf8'), {
    base: dirname(entryCss),
    loadStylesheet: stylesheetLoader(project),
  });
  return compiler.build([...candidates]);
}

/**
 * An esbuild plugin that resolves `react`, `react-dom`, and their subpaths from `resolveDir`
 * wherever they are imported, so a linked kit shares the bundle's one React instead of its own,
 * and builds React in production mode.
 * @param {string} resolveDir
 */
export function oneReactPlugin(resolveDir) {
  return {
    name: 'one-react',
    setup(/** @type {any} */ build) {
      build.initialOptions.define = {
        ...build.initialOptions.define,
        'process.env.NODE_ENV': '"production"',
      };
      build.onResolve({ filter: /^react(-dom)?(\/.*)?$/ }, (/** @type {any} */ args) => {
        if (args.pluginData?.oneReact) return undefined;
        return build.resolve(args.path, {
          kind: args.kind,
          resolveDir,
          pluginData: { oneReact: true },
        });
      });
    },
  };
}

/**
 * @typedef {object} StaticPage
 * @property {string} output File name under the output directory, e.g. `time-zones.html`.
 * @property {string} entry Entry module, relative to the project.
 * @property {string} shell HTML shell with the reader slots, relative to the project.
 */

/**
 * @typedef {object} StaticBundle
 * @property {string} project Absolute directory of the bundle (its `package.json`).
 * @property {import('./reader.mjs').ReaderBundle['esbuild']} esbuild The bundle's esbuild.
 * @property {TailwindCompile} compile The bundle's `tailwindcss` `compile`.
 * @property {StaticPage[]} pages The pages to write.
 * @property {string} [stylesheet] Tailwind entry relative to the project; `src/styles.css`.
 * @property {string[]} [sources] Directories relative to the project scanned for classes; `src`.
 * @property {string[]} [kits] Package files whose directories are scanned too, resolved from the
 *   project; `@learnwy/ui/styles.css` (the kit's sources).
 * @property {string} [outDir] Output directory relative to the project; `dist`.
 * @property {string[]} [target] esbuild targets; `safari17`.
 */

/**
 * Compiles the stylesheet once, then writes every page as one inlined HTML file (UTF-8 output).
 * The compiled sheet is cached under the project's `node_modules/.cache/build`.
 * @param {StaticBundle} options
 * @returns {Promise<string[]>} The absolute paths written, in page order.
 */
export async function buildStaticBundle({
  project,
  esbuild,
  compile,
  pages,
  stylesheet = 'src/styles.css',
  sources = ['src'],
  kits = ['@learnwy/ui/styles.css'],
  outDir = 'dist',
  target = ['safari17'],
}) {
  const fromProject = createRequire(join(project, 'package.json'));
  const kitDirs = await Promise.all(
    kits.map((file) => realpath(dirname(fromProject.resolve(file)))),
  );
  const css = await tailwindStylesheet({
    compile,
    entryCss: resolve(project, stylesheet),
    scan: [...sources.map((dir) => resolve(project, dir)), ...kitDirs],
    project,
  });
  const cache = join(project, 'node_modules/.cache/build');
  await mkdir(cache, { recursive: true });
  const sheet = join(cache, 'styles.css');
  await writeFile(sheet, css);

  const written = [];
  for (const page of pages) {
    const output = resolve(project, outDir, page.output);
    await bundleReader({
      esbuild,
      entry: resolve(project, page.entry),
      shell: resolve(project, page.shell),
      output,
      styles: [sheet],
      target,
      charset: 'utf8',
      plugins: [oneReactPlugin(project)],
    });
    written.push(output);
  }
  return written;
}
