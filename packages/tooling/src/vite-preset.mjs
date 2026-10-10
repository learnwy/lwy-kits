// Vite settings shared by the React apps that a Rust host embeds (the lwy console through
// `web-base`, boundary services through their own crates). The host walks `dist/` and serves
// `/assets/*`, so filenames are predictable (no content hashes), one stylesheet, under `assets/`.

/**
 * @typedef {object} EmbeddedAppOptions
 * @property {string} base Public path the host serves the app under, e.g. `/` or `/canteen-app/`.
 * @property {unknown[]} plugins The app's own Vite plugins (React, Tailwind), created with the
 *   app's installed versions so the preset never resolves a second copy.
 */

/**
 * Returns a Vite user config for an embedded app; pass it to `defineConfig`.
 * @param {EmbeddedAppOptions} options
 */
export function embeddedAppConfig({ base, plugins }) {
  return {
    base,
    plugins,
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
