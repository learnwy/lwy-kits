/** Global symbol holding the single shared React and kit runtime exposed by the host shell. */
export const LWY_WEB_RUNTIME_KEY = 'lwy.web.runtime.v1';

/** Module specifiers externalized by plugin bundles and served through the host Import Map. */
export const SHARED_RUNTIME_MODULES = [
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
] as const;

export type SharedRuntimeModuleId = (typeof SHARED_RUNTIME_MODULES)[number];
export type WebRuntimeModuleMap = Partial<Record<SharedRuntimeModuleId | string, unknown>>;

function runtimeSlot(): Record<symbol, WebRuntimeModuleMap | undefined> {
  return globalThis as unknown as Record<symbol, WebRuntimeModuleMap | undefined>;
}

/**
 * Populate the host's singleton module table before mounting any dynamic ESM plugin.
 * `/sdk/v1/*.js` bridge shims re-export exact references from this table so host and plugins
 * always share one React instance and one Context tree.
 */
export function registerWebRuntime(modules: WebRuntimeModuleMap): Readonly<WebRuntimeModuleMap> {
  const sym = Symbol.for(LWY_WEB_RUNTIME_KEY);
  const slot = runtimeSlot();
  const merged = Object.freeze({ ...(slot[sym] ?? {}), ...modules });
  slot[sym] = merged;
  return merged;
}

/** Resolve a registered host singleton module by specifier, throwing a clear diagnostic if absent. */
export function requireWebRuntimeModule<T = unknown>(specifier: string): T {
  const sym = Symbol.for(LWY_WEB_RUNTIME_KEY);
  const table = runtimeSlot()[sym];
  if (!table || !(specifier in table)) {
    throw new Error(
      `Shared lwy web runtime module "${specifier}" is not registered on Symbol.for("${LWY_WEB_RUNTIME_KEY}").`,
    );
  }
  return table[specifier] as T;
}
