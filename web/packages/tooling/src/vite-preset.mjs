// Vite settings shared by the React apps that a Rust host embeds (the lwy web app through
// `web-base`, boundary services through their own crates). The host walks `dist/` dynamically
// and serves `/assets/*`, so semantic content-hashed chunks and split CSS stay cache-safe and
// debuggable without emitting opaque `index{n}.js` barrels.
import { fileURLToPath, pathToFileURL } from 'node:url';
import { appAliasTarget } from './ts-resolve.mjs';

/**
 * @typedef {object} EmbeddedAppOptions
 * @property {string} base Public path the host serves the app under, e.g. `/` or `/demo-app/`.
 * @property {unknown[]} plugins The app's own Vite plugins (React, Tailwind), created with the
 *   app's installed versions so the preset never resolves a second copy.
 * @property {Record<string, string[]>} [manualChunks] Optional extra vendor/feature chunk groups.
 */

const DEFAULT_EMBEDDED_CHUNKS = {
  'vendor-react': ['react', 'react-dom', 'scheduler'],
  'vendor-router': ['react-router', 'react-router-dom', '@remix-run/router'],
  'vendor-kit': ['@learnwy/ui', '@learnwy/presentation', '@learnwy/host', '@learnwy/plugin-sdk'],
  'vendor-formatters': ['prettier', 'sql-formatter', 'yaml', 'smol-toml'],
};

const DEFAULT_PORTAL_CHUNKS = {
  'vendor-react': ['react', 'react-dom', 'scheduler'],
  'vendor-topology': ['@xyflow/react', '@xyflow/system', '@learnwy/topology', 'zustand'],
  'vendor-kit': ['@learnwy/ui', '@learnwy/presentation', '@learnwy/host'],
};

/**
 * Derive a readable kebab-case chunk name from a Rollup `PreRenderedChunk` so directory barrels
 * (`pages/ai-usage/index.ts`, `features/utilities/json/index.ts`) emit semantic names instead
 * of `index1.js..index77.js`.
 * @param {{ name?: string, facadeModuleId?: string | null, moduleIds?: string[] }} chunkInfo
 * @returns {string}
 */
export function semanticChunkName(chunkInfo) {
  const raw = (chunkInfo?.name ?? 'chunk').trim();
  if (raw && raw !== 'index' && !/^index\d+$/.test(raw)) {
    return raw;
  }
  const source =
    chunkInfo?.facadeModuleId ||
    chunkInfo?.moduleIds?.find((id) => !id.includes('/node_modules/') && !id.startsWith('\0')) ||
    '';
  const normalized = source.replaceAll('\\', '/');
  /** @type {Array<[RegExp, (m: RegExpExecArray) => string]>} */
  const rules = [
    [
      /\/src\/pages\/([^/]+)(?:\/([^/]+))?\/index\.[^/]+$/,
      (m) => `page-${m[2] ? `${m[1]}-${m[2]}` : m[1]}`,
    ],
    [/\/src\/features\/utilities\/([^/]+)\//, (m) => `util-${m[1]}`],
    [/\/src\/features\/life\/([^/]+)\//, (m) => `life-${m[1]}`],
    [/\/src\/features\/([^/]+)\//, (m) => `feat-${m[1]}`],
    [/\/src\/components\/([^/]+)\//, (m) => `ui-${m[1]}`],
    [/\/packages\/([^/]+)\/src\//, (m) => `kit-${m[1]}`],
    [/\/([^/]+)\/index\.[^/]+$/, (m) => m[1]],
  ];
  for (const [pattern, format] of rules) {
    const match = pattern.exec(normalized);
    if (match) {
      return format(match)
        .toLowerCase()
        .replace(/[^a-z0-9-]+/g, '-')
        .replace(/^-+|-+$/g, '');
    }
  }
  return raw || 'chunk';
}

/**
 * The app alias for Vite: `@/<path>` names `<path>` under the `src/` of the importing file's
 * package (the nearest package.json above it), the rule each app's tsconfig `paths` and
 * `@learnwy/tooling/ts-resolve` follow. Resolving per importer rather than with a fixed alias keeps
 * a kit file that a consumer bundles from ever reaching the consumer's `src/`.
 */
export function appAlias() {
  return {
    name: 'lwy-app-alias',
    enforce: 'pre',
    /**
     * @this {{ resolve: (id: string, importer?: string, options?: object) => Promise<unknown> }}
     * @param {string} source
     * @param {string | undefined} importer
     */
    async resolveId(source, importer) {
      if (!source.startsWith('@/') || !importer) return null;
      const target = appAliasTarget(source, pathToFileURL(importer).href);
      if (target === source) return null;
      return this.resolve(fileURLToPath(target), importer, { skipSelf: true });
    },
  };
}

/**
 * Splits third-party libraries into long-lived hashed chunks while letting dynamic `import()`
 * boundaries emit per-view lazy bundles.
 * @param {Record<string, string[]>} groups
 * @returns {(id: string) => string | undefined}
 */
function chunkMatcher(groups) {
  const entries = Object.entries(groups);
  return (id) => {
    const normalized = id.replaceAll('\\', '/');
    for (const [chunkName, patterns] of entries) {
      for (const pattern of patterns) {
        if (
          normalized.includes(`/node_modules/${pattern}/`) ||
          normalized.includes(`/packages/${pattern.replace('@learnwy/', '')}/src/`)
        ) {
          return chunkName;
        }
      }
    }
    return undefined;
  };
}

/**
 * Returns a Vite user config for an embedded app; pass it to `defineConfig`.
 * @param {EmbeddedAppOptions} options
 */
export function embeddedAppConfig({ base, plugins, manualChunks = {} }) {
  const groups = { ...DEFAULT_EMBEDDED_CHUNKS, ...manualChunks };
  return {
    base,
    plugins: [appAlias(), ...plugins],
    // Vite bundles each web worker with its own plugin list, which needs the alias too.
    worker: { plugins: () => [appAlias()] },
    build: {
      outDir: 'dist',
      emptyOutDir: true,
      target: 'es2020',
      cssCodeSplit: true,
      rollupOptions: {
        output: {
          entryFileNames: 'assets/[name]-[hash:8].js',
          chunkFileNames: (
            /** @type {{ name?: string, facadeModuleId?: string | null, moduleIds?: string[] }} */ chunkInfo,
          ) => `assets/${semanticChunkName(chunkInfo)}-[hash:8].js`,
          assetFileNames: 'assets/[name]-[hash:8][extname]',
          manualChunks: chunkMatcher(groups),
        },
      },
    },
  };
}

/**
 * Bare specifiers provided at runtime by the lwy Web shell's Import Map (`/assets/sdk-v1/*.js`)
 * so a same-tree Boundary plugin (`plugin.js`) shares the host's single React and `@learnwy/ui`
 * instance with zero duplicate bundling.
 */
export const SHARED_PLUGIN_EXTERNALS = [
  'react',
  'react/jsx-runtime',
  'react/jsx-dev-runtime',
  'react-dom',
  'react-dom/client',
  'react-router-dom',
  '@learnwy/presentation',
  '@learnwy/presentation/countries',
  '@learnwy/presentation/markdown',
  '@learnwy/host',
  '@learnwy/ui',
  '@learnwy/ui/time',
  '@learnwy/ui/outcome',
  '@learnwy/plugin-sdk',
];

const SHARED_PLUGIN_EXTERNAL_SET = new Set(SHARED_PLUGIN_EXTERNALS);

/**
 * @typedef {object} PluginModuleOptions
 * @property {string} [base] Public path the host serves the plugin bundle under, e.g. `/ext/demo/`.
 * @property {string} [entry] Plugin module entry path relative to package root; defaults to `src/plugin.tsx`.
 * @property {boolean} [emptyOutDir] Clear `dist/` before emitting `plugin.js`; set `false` when co-located with a standalone `index.html` build.
 * @property {unknown[]} plugins The package's Vite plugins (React, Tailwind).
 */

/**
 * Returns a Vite user config that builds a same-tree Boundary plugin into `dist/plugin.js` (and
 * `dist/plugin.css` when styles are imported), externalizing shared host runtime packages so they
 * resolve through the host's Import Map at runtime.
 * @param {PluginModuleOptions} options
 */
export function pluginModuleConfig({
  base = './',
  entry = 'src/plugin.tsx',
  emptyOutDir = true,
  plugins,
}) {
  return {
    base,
    plugins: [appAlias(), ...plugins],
    worker: { plugins: () => [appAlias()] },
    build: {
      outDir: 'dist',
      emptyOutDir,
      target: 'es2020',
      cssCodeSplit: false,
      rollupOptions: {
        input: { plugin: entry },
        preserveEntrySignatures: 'exports-only',
        external: (/** @type {string} */ id) => SHARED_PLUGIN_EXTERNAL_SET.has(id),
        output: {
          format: 'es',
          entryFileNames: '[name].js',
          chunkFileNames: 'chunks/[name]-[hash:8].js',
          assetFileNames: (/** @type {{ name?: string }} */ assetInfo) =>
            assetInfo.name?.endsWith('.css') ? 'plugin.css' : 'assets/[name]-[hash:8][extname]',
        },
      },
    },
  };
}

/**
 * @typedef {object} StaticPortalOptions
 * @property {string} [base] Public base path; defaults to `./` so the same bundle runs under
 *   root static preview hosts and `/ext-app/<name>/` mounts.
 * @property {unknown[]} plugins The app's own Vite plugins (React, Tailwind).
 * @property {Record<string, string[]>} [manualChunks] Optional extra vendor/feature chunk groups.
 */

/**
 * Returns a Vite user config for a multi-chunk static portal with dynamic `import()` splitting.
 * @param {StaticPortalOptions} options
 */
export function staticPortalConfig({ base = './', plugins, manualChunks = {} }) {
  const groups = { ...DEFAULT_PORTAL_CHUNKS, ...manualChunks };
  return {
    base,
    plugins: [appAlias(), ...plugins],
    worker: { plugins: () => [appAlias()] },
    build: {
      outDir: 'dist',
      emptyOutDir: true,
      target: 'es2020',
      cssCodeSplit: true,
      rollupOptions: {
        output: {
          entryFileNames: 'assets/[name]-[hash:8].js',
          chunkFileNames: (
            /** @type {{ name?: string, facadeModuleId?: string | null, moduleIds?: string[] }} */ chunkInfo,
          ) => `assets/${semanticChunkName(chunkInfo)}-[hash:8].js`,
          assetFileNames: 'assets/[name]-[hash:8][extname]',
          manualChunks: chunkMatcher(groups),
        },
      },
    },
  };
}
