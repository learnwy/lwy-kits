// `pnpm run dist`: build each published package into its `dist/`, the only directory npm receives
// (`make pack` packs it, `make publish` publishes it). The sources stay as they are for the
// workspace and its linked consumers; `dist/` holds:
// - one ESM bundle per JavaScript export (esbuild, code split, dependencies left as imports), so a
//   consumer never sees the kit's `#ui/*` subpath imports or TypeScript sources;
// - the declarations (`types/`, from tsc), whose `#ui/*` imports the manifest maps for TypeScript;
// - the style sheets, at the same paths as in `src/`;
// - a generated package.json (no scripts, no dev dependencies, `workspace:`/`catalog:` resolved,
//   `publishConfig.registry` pinned to public npm), the licence, a short README, and an `.npmrc`
//   with the same registry (npm leaves it out of the tarball).
// Each package is checked after it is built: every manifest target exists, no TypeScript source
// or `#ui/` specifier is left, and `@learnwy/ui/standalone` reaches no `@learnwy/host` code.
import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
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
  // The bundles resolve `#ui/*` themselves; the declarations still import through it.
  const imports = pkg.imports
    ? Object.fromEntries(
        Object.entries(pkg.imports).map(([key, target]) => [key, { types: declaration(target) }]),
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
      ? `

Import \`${pkg.name}/styles.css\` once at the app entry. It is Tailwind CSS v4: add an \`@source\`
for this package's \`dist\` so the classes it uses are generated. A page that never runs in an lwy
host imports \`${pkg.name}/standalone\`.`
      : ''
  }

## Licence

${LICENSE} (see \`LICENSE\`): an app that bundles this package and is distributed must be
GPL-3.0-compatible.
`;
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
  for (const file of built) {
    if (/\.tsx?$/.test(file) && !file.endsWith('.d.ts'))
      problems.push(`${file}: TypeScript source`);
    const text = readFileSync(join(dir, file), 'utf8');
    if (file.endsWith('.js') && /['"]#ui\//.test(text)) problems.push(`${file}: a #ui/ import`);
    if (text.includes('@lwy/')) problems.push(`${file}: the retired @lwy scope`);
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
    logLevel: 'warning',
  });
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
  const published = manifest(pkg, versions);
  writeFileSync(join(out, 'package.json'), `${JSON.stringify(published, null, 2)}\n`);
  writeFileSync(join(out, 'README.md'), readme(pkg));
  cpSync(join(root, 'LICENSE'), join(out, 'LICENSE'));
  // For npm run inside dist/ (npm pack, npm publish); npm never packs an .npmrc.
  writeFileSync(join(out, '.npmrc'), `registry=${REGISTRY}\n`);
  const problems = verify(out, published, metafile);
  if (problems.length > 0) {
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
for (const packageDir of packages) await buildPackage(packageDir, versions);
