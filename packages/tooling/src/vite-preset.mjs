// Vite settings shared by the React apps that a Rust host embeds (the lwy web app through
// `web-base`, boundary services through their own crates). The host walks `dist/` and serves
// `/assets/*`, so filenames are predictable (no content hashes), one stylesheet, under `assets/`.
import { fileURLToPath, pathToFileURL } from 'node:url';
import { appAliasTarget } from './ts-resolve.mjs';

/**
 * @typedef {object} EmbeddedAppOptions
 * @property {string} base Public path the host serves the app under, e.g. `/` or `/canteen-app/`.
 * @property {unknown[]} plugins The app's own Vite plugins (React, Tailwind), created with the
 *   app's installed versions so the preset never resolves a second copy.
 */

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
 * Returns a Vite user config for an embedded app; pass it to `defineConfig`.
 * @param {EmbeddedAppOptions} options
 */
export function embeddedAppConfig({ base, plugins }) {
  return {
    base,
    plugins: [appAlias(), ...plugins],
    // Vite bundles each web worker with its own plugin list, which needs the alias too.
    worker: { plugins: () => [appAlias()] },
    build: {
      outDir: 'dist',
      emptyOutDir: true,
      target: 'es2020',
      cssCodeSplit: false,
      rollupOptions: {
        output: {
          entryFileNames: 'assets/[name].js',
          chunkFileNames: 'assets/[name].js',
          assetFileNames: 'assets/[name][extname]',
        },
      },
    },
  };
}
