// Bundler for offline readers: one HTML file that a `WKWebView` (or a browser) opens from a file
// URL, with the script, the styles, and optional JSON data inlined and no network resource. The
// reader supplies its HTML shell with the slots below, its entry module, its stylesheets (the
// generated `@learnwy/presentation/tokens.css` first), and its own esbuild.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';

/** Slots a reader's HTML shell contains; each is replaced once. */
export const readerSlots = Object.freeze({
  styles: '/* READER_STYLES */',
  data: '/* READER_DATA */',
  script: '/* READER_SCRIPT */',
});

// Valid in JSON, but line terminators for older JavaScript parsers.
const LINE_SEPARATOR = String.fromCharCode(0x2028);
const PARAGRAPH_SEPARATOR = String.fromCharCode(0x2029);

/**
 * Text that cannot close the inline `<script>` element it is placed in.
 * @param {string} code
 */
export function inlineScript(code) {
  return code.replace(/<\/script/gi, '<\\/script');
}

/**
 * Text that cannot close the inline `<style>` element it is placed in.
 * @param {string} css
 */
export function inlineStyle(css) {
  return css.replace(/<\/style/gi, '<\\/style');
}

/**
 * JSON for a `<script type="application/json">` element: no `<`, and no JS line separators.
 * @param {unknown} value
 */
export function inlineJson(value) {
  return JSON.stringify(value)
    .replaceAll('<', '\\u003c')
    .replaceAll(LINE_SEPARATOR, '\\u2028')
    .replaceAll(PARAGRAPH_SEPARATOR, '\\u2029');
}

/**
 * Fills a shell's slots. A slot the shell lacks for a value that was given is an error, so a
 * renamed slot cannot silently drop the script or the data.
 * @param {string} shell
 * @param {{ styles: string, script: string, data?: string }} parts
 */
export function fillReaderShell(shell, { styles, script, data }) {
  // The script goes last, so slot-like text inside the bundle is never mistaken for a slot.
  const parts = { styles, ...(data === undefined ? {} : { data }), script };
  let html = shell;
  for (const [name, text] of Object.entries(parts)) {
    const slot = readerSlots[/** @type {keyof typeof readerSlots} */ (name)];
    if (!html.includes(slot)) throw new Error(`Reader shell has no ${slot} slot`);
    html = html.replace(slot, () => text);
  }
  return html;
}

/**
 * @typedef {object} ReaderBundle
 * @property {{ build: (options: object) => Promise<{ outputFiles: { path: string, text: string }[] }> }} esbuild
 *   The reader's installed esbuild module.
 * @property {string} entry Absolute path of the entry module.
 * @property {string} shell Absolute path of the HTML shell.
 * @property {string} output Absolute path of the HTML file to write.
 * @property {string[]} [styles] Stylesheets inlined first, in order; CSS the entry imports follows.
 * @property {unknown} [data] Payload for the data slot.
 * @property {string[]} [target] esbuild targets; defaults to the readers' WebKit floor.
 * @property {'ascii' | 'utf8'} [charset] esbuild's output charset: `ascii` (its default) escapes
 *   non-ASCII text, `utf8` keeps it, which is smaller for a shell that declares UTF-8.
 * @property {object[]} [plugins] esbuild plugins, e.g. a virtual content module.
 */

/**
 * Bundles the entry as a minified IIFE, inlines everything into the shell, and writes `output`.
 * @param {ReaderBundle} options
 * @returns {Promise<string>} The written HTML.
 */
export async function bundleReader({
  esbuild,
  entry,
  shell,
  output,
  styles = [],
  data,
  target = ['safari17'],
  charset = 'ascii',
  plugins = [],
}) {
  const bundled = await esbuild.build({
    entryPoints: [entry],
    outfile: 'reader.js',
    bundle: true,
    write: false,
    minify: true,
    format: 'iife',
    platform: 'browser',
    target,
    charset,
    legalComments: 'none',
    plugins,
  });
  const script = bundled.outputFiles.filter((file) => file.path.endsWith('.js'));
  if (script.length !== 1) throw new Error('A reader bundle must produce exactly one script');
  const imported = bundled.outputFiles
    .filter((file) => file.path.endsWith('.css'))
    .map((file) => file.text);
  const sheets = await Promise.all(styles.map((path) => readFile(path, 'utf8')));
  const html = fillReaderShell(await readFile(shell, 'utf8'), {
    styles: inlineStyle([...sheets, ...imported].join('\n')),
    script: inlineScript(script[0].text),
    data: data === undefined ? undefined : inlineJson(data),
  });
  await mkdir(dirname(output), { recursive: true });
  await writeFile(output, html);
  return html;
}
