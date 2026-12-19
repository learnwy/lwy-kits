// Node test helper: load TypeScript and TSX modules through Vite's SSR transform. Node's own
// type stripping cannot resolve extensionless relative imports, barrels, JSX, or a package whose
// entry is TypeScript, so behavior tests of such modules load them here instead. The app alias
// (`@/`, the importing package's `src/`) resolves as in the Vite preset.
import { appAlias } from './vite-preset.mjs';

/**
 * @typedef {object} SsrLoader
 * @property {(path: string) => Promise<Record<string, any>>} load Loads a module by its path
 *   relative to the loader's root, e.g. `/src/navigation/navigation.ts`.
 * @property {() => Promise<void>} close Stops the server; call it from the test's `after` hook.
 */

/**
 * @param {object} options
 * @param {(config: object) => Promise<any>} options.createServer Vite's `createServer`, from the
 *   caller's installed Vite.
 * @param {string} options.root Absolute directory that module paths are relative to.
 * @param {string[]} [options.dedupe] Packages resolved once from `root`, as the React plugin does
 *   for a production build: a linked kit (`@learnwy/ui`) and the test must share one React.
 * @returns {Promise<SsrLoader>}
 */
export async function createSsrLoader({ createServer, root, dedupe = ['react', 'react-dom'] }) {
  const server = await createServer({
    configFile: false,
    root,
    plugins: [appAlias()],
    resolve: { dedupe },
    server: { middlewareMode: true, hmr: false, ws: false },
    appType: 'custom',
  });
  return {
    load: (path) => server.ssrLoadModule(path),
    close: () => server.close(),
  };
}
