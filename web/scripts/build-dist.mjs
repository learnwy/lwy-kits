// `pnpm run dist`: build each published package into its `dist/`, the only directory npm receives
// (`make pack` packs it, `make publish` publishes it). The sources stay as they are for the
// workspace and its linked consumers; `dist/` holds:
// - one ESM bundle per JavaScript export (esbuild, code split, dependencies left as imports), so a
//   consumer never sees the kit's `#ui/*` subpath imports or TypeScript sources;
// - the declarations (`types/`, from tsc), whose `#ui/*` imports the manifest maps for TypeScript;
// - the style sheets, at the same paths as in `src/`, and for a package exporting `styles.css`
//   (Tailwind CSS v4 source) a `compiled.css`: that sheet compiled by Tailwind over every class
//   the package's sources name, plain CSS an app without Tailwind imports instead;
// - a generated package.json (no scripts, no dev dependencies, `workspace:`/`catalog:` resolved,
//   `publishConfig.registry` pinned to public npm), the licence, a short README, and an `.npmrc`
//   with the same registry (npm leaves it out of the tarball).
// Each package is checked after it is built: every manifest target exists, no TypeScript source
// or `#ui/` specifier is left, and `@learnwy/ui/standalone` reaches no `@learnwy/host` code.
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { tailwindStylesheet } from '@learnwy/tooling/static-bundle';
import { build, transform } from 'esbuild';
import { compile } from 'tailwindcss';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const COMPILED_CSS = 'compiled.css';
const LICENSE = 'GPL-3.0-only';
// The machine's npm config may name another registry; every publish path pins this one.
const REGISTRY = 'https://registry.npmjs.org/';

/** `name version` pairs of the workspace catalog (pnpm-workspace.yaml's `catalog:` block). */
function catalog() {
  const versions = new Map();
  let inside = false;
  for (const line of readFileSync(join(root, 'pnpm-workspace.yaml'), 'utf8').split('\n')) {
    if (/^catalog:\s*$/.test(line)) inside = true;
    else if (inside && /^\S/.test(line)) inside = false;
    else if (inside && /^\s+[^\s#]/.test(line)) {
      const [name, version] = line.trim().split(/:\s+/);
      versions.set(name.replace(/^'|'$/g, ''), version.replace(/^'|'$/g, ''));
    }
  }
  return versions;
}

const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));

/**
 * The published range of each dependency: a caret on the catalog pin, and exactly the sibling's
 * version, since the packages are released in lockstep and any release may break another.
 */
function publishedDependencies(dependencies = {}, versions) {
  return Object.fromEntries(
    Object.entries(dependencies).map(([name, spec]) => {
      if (spec === 'catalog:') return [name, `^${versions.get(name)}`];
      if (spec.startsWith('workspace:')) {
        const sibling = readJson(join(root, 'packages', name.split('/')[1], 'package.json'));
        return [name, sibling.version];
      }
      return [name, spec];
    }),
  );
}

/** Every file under `dir`, relative to it. */
function files(dir, base = dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    return entry.isDirectory() ? files(path, base) : [relative(base, path)];
  });
}

const fromSrc = (target) => target.replace(/^\.\/src\//, '');
const declaration = (target) => `./types/${fromSrc(target).replace(/\.tsx?$/, '.d.ts')}`;
const entryName = (key) => (key === '.' ? 'index' : key.slice(2));

/** The manifest npm receives: only what a consumer resolves, all of it under `dist/`. */
function manifest(pkg, versions) {
  const exports = {};
  for (const [key, target] of Object.entries(pkg.exports)) {
    exports[key] = /\.tsx?$/.test(target)
      ? { types: declaration(target), default: `./${entryName(key)}.js` }
      : `./${fromSrc(target)}`;
  }
  if (pkg.exports['./styles.css']) exports[`./${COMPILED_CSS}`] = `./${COMPILED_CSS}`;
  // Declarations keep the source aliases. Test helpers stay in the workspace.
  const imports = pkg.imports
    ? Object.fromEntries(
        Object.entries(pkg.imports)
          .filter(([, target]) => target.startsWith('./src/'))
          .map(([key, target]) => [key, { types: declaration(target) }]),
      )
    : undefined;
  const main = exports['.'];
  return {
    name: pkg.name,
    version: pkg.version,
    description: pkg.description,
    license: LICENSE,
    type: 'module',
    sideEffects: ['*.css', '**/*.css'],
    ...(main ? { main: main.default, types: main.types } : {}),
    exports,
    ...(imports ? { imports } : {}),
    ...(pkg.peerDependencies ? { peerDependencies: pkg.peerDependencies } : {}),
    ...(pkg.peerDependenciesMeta ? { peerDependenciesMeta: pkg.peerDependenciesMeta } : {}),
    dependencies: publishedDependencies(pkg.dependencies, versions),
    publishConfig: { access: 'public', registry: REGISTRY },
  };
}

function readme(pkg) {
  return `# ${pkg.name}

${pkg.description}

## Status

This package is part of lwy, learnwy's personal tool, and is published so learnwy's own projects
can install it. It follows lwy's needs, not a stable public API: it is 0.x, and any release,
including a patch, may make breaking changes without notice. Pin an exact version and upgrade
deliberately. \`@learnwy/presentation\`, \`@learnwy/host\`, and \`@learnwy/ui\` are released together
at the same version and depend on each other's exact version. There is no support or issue
tracker, and the source repository is private.

## Use

ES modules for a bundler (Vite, esbuild, webpack) with TypeScript declarations; resolve with
\`moduleResolution: "bundler"\`.${pkg.peerDependencies ? ' Peer dependencies: React 19.3 and React DOM 19.3.' : ''}${
    pkg.exports['./styles.css']
      ? ` A page that never runs in an
lwy host imports \`${pkg.name}/standalone\`.

The components are styled with Tailwind CSS v4 classes. Import one stylesheet, once, at the app
entry:

- **Any app:** \`${pkg.name}/${COMPILED_CSS}\`, plain CSS with everything the components use
  (Tailwind's preflight reset, the lwy design tokens, and each utility class the package names).
  The app needs no Tailwind.
- **An app built with Tailwind CSS v4** that wants the lwy tokens as utilities in its own markup
  (\`bg-panel\`, \`text-fg-muted\`): \`@import "${pkg.name}/styles.css";\` in its Tailwind entry
  stylesheet, in place of \`@import "tailwindcss";\` (the sheet imports Tailwind itself), plus an
  \`@source\` for the installed package (for example \`@source "../node_modules/${pkg.name}";\`) so
  Tailwind generates the classes the components use. \`tailwindcss\` 4 is an optional peer
  dependency for this case only.`
      : ''
  }

## Licence

${LICENSE} (see \`LICENSE\`): an app that bundles this package and is distributed must be
GPL-3.0-compatible.
`;
}

/**
 * An unminified esbuild bundle names each source module in a `// <input path>` line, which would
 * publish the private repository's source layout. Removes exactly those lines: each input in the
 * build's metafile, on a line of its own.
 */
function stripModulePathComments(dir, metafile) {
  const markers = new Set(Object.keys(metafile.inputs).map((input) => `// ${input}`));
  for (const output of Object.keys(metafile.outputs).filter((path) => path.endsWith('.js'))) {
    const path = join(dir, output);
    const lines = readFileSync(path, 'utf8').split('\n');
    writeFileSync(path, lines.filter((line) => !markers.has(line.trim())).join('\n'));
  }
}

/** Problems with a built package; empty when it is sound. */
function verify(dir, published, metafile) {
  const problems = [];
  if (published.publishConfig.registry !== REGISTRY)
    problems.push(`publishConfig.registry is not ${REGISTRY}`);
  if (readFileSync(join(dir, '.npmrc'), 'utf8').trim() !== `registry=${REGISTRY}`)
    problems.push(`.npmrc does not pin registry=${REGISTRY}`);
  const built = files(dir).filter((file) => file !== '.npmrc');
  for (const value of Object.values(published.exports)) {
    for (const target of typeof value === 'string' ? [value] : Object.values(value)) {
      if (!existsSync(join(dir, target))) problems.push(`export target ${target} is missing`);
    }
  }
  for (const value of Object.values(published.imports ?? {})) {
    if (!value.types.includes('*') && !existsSync(join(dir, value.types)))
      problems.push(`import target ${value.types} is missing`);
  }
  // The compiled sheet is plain CSS: nothing left for Tailwind, and the components' classes in it.
  if (published.exports[`./${COMPILED_CSS}`]) {
    const css = readFileSync(join(dir, COMPILED_CSS), 'utf8');
    const directive = css.match(/@(import|theme|apply|source|utility|custom-variant|tailwind)\b/);
    if (directive) problems.push(`${COMPILED_CSS}: Tailwind source left (@${directive[1]})`);
    for (const utility of ['.bg-panel', '.text-fg-muted', '.px-3', '.lwy-nav-group'])
      if (!css.includes(utility)) problems.push(`${COMPILED_CSS}: no ${utility}`);
  }
  for (const file of built) {
    if (/\.tsx?$/.test(file) && !file.endsWith('.d.ts'))
      problems.push(`${file}: TypeScript source`);
    const text = readFileSync(join(dir, file), 'utf8');
    if (file.endsWith('.js') && /['"]#ui\//.test(text)) problems.push(`${file}: a #ui/ import`);
    if (text.includes('@lwy/')) problems.push(`${file}: the retired @lwy scope`);
    // No trace of the private sources: a source map, a link to one, or a module path comment.
    if (file.endsWith('.map')) problems.push(`${file}: a source map`);
    if (/sourceMappingURL|"sourcesContent"/.test(text)) problems.push(`${file}: a source map link`);
    if (/^\s*\/\/ (?:\.\.\/|src\/|node_modules\/)\S+$/m.test(text))
      problems.push(`${file}: a source path comment`);
  }
  // The standalone entry and every chunk it loads import nothing from the host.
  const outputs = metafile.outputs;
  const standalone = Object.keys(outputs).find((path) => path.endsWith('/standalone.js'));
  if (standalone) {
    const seen = new Set();
    const pending = [standalone];
    while (pending.length > 0) {
      const path = pending.pop();
      if (seen.has(path)) continue;
      seen.add(path);
      for (const { path: target, external } of outputs[path].imports) {
        if (external && target.startsWith('@learnwy/host'))
          problems.push(`${relative(dir, path)} imports ${target}`);
        else if (!external) pending.push(target);
      }
    }
  }
  return problems;
}

async function buildPackage(packageDir, versions) {
  const dir = join(root, packageDir);
  const pkg = readJson(join(dir, 'package.json'));
  const out = join(dir, 'dist');
  rmSync(out, { recursive: true, force: true });
  const external = Object.keys({ ...pkg.dependencies, ...pkg.peerDependencies }).flatMap((name) => [
    name,
    `${name}/*`,
  ]);
  const entryPoints = Object.fromEntries(
    Object.entries(pkg.exports)
      .filter(([, target]) => /\.tsx?$/.test(target))
      .map(([key, target]) => [entryName(key), join(dir, target)]),
  );
  const { metafile } = await build({
    absWorkingDir: dir,
    entryPoints,
    outdir: out,
    bundle: true,
    splitting: true,
    format: 'esm',
    platform: 'browser',
    target: 'es2020',
    jsx: 'automatic',
    chunkNames: 'chunks/[name]-[hash]',
    external,
    metafile: true,
    sourcemap: false,
    logLevel: 'warning',
  });
  stripModulePathComments(dir, metafile);
  execFileSync(
    join(root, 'node_modules/.bin/tsc'),
    [
      '--project',
      join(dir, 'tsconfig.json'),
      '--noEmit',
      'false',
      '--declaration',
      '--emitDeclarationOnly',
      '--rootDir',
      join(dir, 'src'),
      '--outDir',
      join(out, 'types'),
    ],
    { stdio: 'inherit' },
  );
  for (const file of files(join(dir, 'src')).filter((path) => path.endsWith('.css')))
    cpSync(join(dir, 'src', file), join(out, file));
  if (pkg.exports['./styles.css']) {
    const css = await tailwindStylesheet({
      compile,
      entryCss: join(dir, pkg.exports['./styles.css']),
      scan: [join(dir, 'src')],
      project: root,
    });
    const { code } = await transform(css, { loader: 'css', minify: true });
    writeFileSync(join(out, COMPILED_CSS), code);
  }
  const published = manifest(pkg, versions);
  writeFileSync(join(out, 'package.json'), `${JSON.stringify(published, null, 2)}\n`);
  writeFileSync(join(out, 'README.md'), readme(pkg));
  cpSync(join(root, 'LICENSE'), join(out, 'LICENSE'));
  // For npm run inside dist/ (npm pack, npm publish); npm never packs an .npmrc.
  writeFileSync(join(out, '.npmrc'), `registry=${REGISTRY}\n`);
  const problems = verify(out, published, metafile);
  if (problems.length > 0) {
    // Continue with the remaining packages; the process exits non-zero after the loop.
    process.stderr.write(`${pkg.name}: dist is not publishable:\n  ${problems.join('\n  ')}\n`);
    process.exitCode = 1;
    return;
  }
  process.stdout.write(`${pkg.name}@${pkg.version}: ${relative(root, out)}\n`);
}

const packages = process.argv.slice(2);
if (packages.length === 0) {
  process.stderr.write('usage: build-dist.mjs <package dir>...\n');
  process.exit(2);
}
const versions = catalog();
// Build every requested package even if one fails publishability checks; `buildPackage` records
// that failure on `process.exitCode` instead of throwing, so the final process status is non-zero.
for (const packageDir of packages) await buildPackage(packageDir, versions);
