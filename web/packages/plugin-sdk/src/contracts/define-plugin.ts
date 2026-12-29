import type { LwyPlugin, LwyPluginSpec } from './types';

/**
 * Declare a same-tree React plugin loaded by the lwy Web shell (`/ext/<id>/plugin.js`).
 * The host renders outer page chrome, underline tabs, error boundaries, and scoped authentication;
 * the plugin supplies only declarative tab/route descriptors and domain components.
 */
export function definePlugin(spec: LwyPluginSpec): LwyPlugin {
  if (!spec.id || spec.id.trim() === '') {
    throw new Error('definePlugin requires a non-empty extension id.');
  }
  if ((!spec.tabs || spec.tabs.length === 0) && !spec.component) {
    throw new Error(`Plugin "${spec.id}" must declare either tabs or a root component.`);
  }
  return Object.freeze({
    ...spec,
    __lwyPluginVersion: 1 as const,
  });
}

/** Runtime type guard verifying whether a dynamically imported module default export is a {@link LwyPlugin}. */
export function isLwyPlugin(candidate: unknown): candidate is LwyPlugin {
  return (
    typeof candidate === 'object' &&
    candidate !== null &&
    '__lwyPluginVersion' in candidate &&
    (candidate as { __lwyPluginVersion?: unknown }).__lwyPluginVersion === 1 &&
    typeof (candidate as { id?: unknown }).id === 'string'
  );
}
