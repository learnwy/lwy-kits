// Node module-resolution hook: resolve an extensionless relative TypeScript import the way `tsc`
// and Vite do. Sources import `./catalog`, never `./catalog.ts`; Node's type stripping loads the
// `.ts` file but does not search for it, so a relative specifier that fails to resolve is retried
// with these suffixes, in order. Registered by `@lwy/tooling/ts-resolve`
// (`ts-resolve-register.mjs`); the hook itself is `@lwy/tooling/ts-resolve/hooks`.

const SUFFIXES = ['.ts', '.tsx', '/index.ts', '/index.tsx'];
const RETRYABLE = new Set(['ERR_MODULE_NOT_FOUND', 'ERR_UNSUPPORTED_DIR_IMPORT']);

/** @param {string} specifier */
function isRelative(specifier) {
  return specifier.startsWith('./') || specifier.startsWith('../');
}

/**
 * The `resolve` hook of `module.register`.
 * @param {string} specifier
 * @param {object} context
 * @param {(specifier: string, context?: object) => Promise<object>} nextResolve
 * @returns {Promise<object>}
 */
export async function resolve(specifier, context, nextResolve) {
  try {
    return await nextResolve(specifier, context);
  } catch (error) {
    if (!isRelative(specifier) || !RETRYABLE.has(/** @type {any} */ (error)?.code)) throw error;
    for (const suffix of SUFFIXES) {
      try {
        return await nextResolve(specifier + suffix, context);
      } catch (retry) {
        if (/** @type {any} */ (retry)?.code !== 'ERR_MODULE_NOT_FOUND') throw retry;
      }
    }
    throw error;
  }
}
