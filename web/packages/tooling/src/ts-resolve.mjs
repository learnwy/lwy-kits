// Node module-resolution hook: resolve TypeScript specifiers the way `tsc` and the bundlers do.
//
// - Extensionless: sources import `./catalog`, never `./catalog.ts`; Node's type stripping loads
//   the `.ts` file but does not search for it, so a relative, `#` (package.json `imports`), or
//   app-alias specifier that fails to resolve is retried with these suffixes, in order.
// - The app alias: `@/<path>` names `<path>` under the `src/` of the importing file's package
//   (the nearest package.json above it), as each app's tsconfig `paths` and the Vite preset's
//   resolver do. A kit package never uses it (lwy-standards `no-app-alias`).
//
// Registered by `@learnwy/tooling/ts-resolve` (`ts-resolve-register.mjs`); the hook itself is
// `@learnwy/tooling/ts-resolve/hooks`.
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const SUFFIXES = ['.ts', '.tsx', '/index.ts', '/index.tsx'];
const RETRYABLE = new Set(['ERR_MODULE_NOT_FOUND', 'ERR_UNSUPPORTED_DIR_IMPORT']);

/** @param {string} specifier */
function isRetried(specifier) {
  return (
    specifier.startsWith('./') ||
    specifier.startsWith('../') ||
    specifier.startsWith('#') ||
    specifier.startsWith('file:')
  );
}

/**
 * The file URL `@/<path>` names from `parentURL`: `<path>` under the `src/` beside the nearest
 * package.json above the importer; the specifier unchanged when there is no such package.
 * @param {string} specifier
 * @param {string | undefined} parentURL
 */
export function appAliasTarget(specifier, parentURL) {
  if (!specifier.startsWith('@/') || !parentURL?.startsWith('file:')) return specifier;
  let dir = dirname(fileURLToPath(parentURL));
  for (;;) {
    if (existsSync(join(dir, 'package.json'))) {
      return pathToFileURL(join(dir, 'src', specifier.slice(2))).href;
    }
    const up = dirname(dir);
    if (up === dir) return specifier;
    dir = up;
  }
}

/**
 * The `resolve` hook of `module.register`.
 * @param {string} specifier
 * @param {{ parentURL?: string }} context
 * @param {(specifier: string, context?: object) => Promise<object>} nextResolve
 * @returns {Promise<object>}
 */
export async function resolve(specifier, context, nextResolve) {
  const target = appAliasTarget(specifier, context?.parentURL);
  try {
    return await nextResolve(target, context);
  } catch (error) {
    if (!isRetried(target) || !RETRYABLE.has(/** @type {any} */ (error)?.code)) throw error;
    for (const suffix of SUFFIXES) {
      try {
        return await nextResolve(target + suffix, context);
      } catch (retry) {
        if (/** @type {any} */ (retry)?.code !== 'ERR_MODULE_NOT_FOUND') throw retry;
      }
    }
    throw error;
  }
}
