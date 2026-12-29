import type { AppearanceMode, Locale } from '@learnwy/presentation';
import { catalogLanguage } from '@learnwy/presentation';
import type { ComponentType, ReactNode } from 'react';

/** Localized text descriptor accepted by declarative plugin titles, descriptions, and tabs. */
export type PluginText =
  | string
  | { readonly en: string; readonly 'zh-Hans'?: string }
  | ((locale: Locale) => ReactNode);

/** Resolve a {@link PluginText} value under the active host locale. */
export function resolvePluginText(value: PluginText | undefined, locale: Locale): ReactNode {
  if (value === undefined) return undefined;
  if (typeof value === 'function') return value(locale);
  if (typeof value === 'string') return value;
  const lang = catalogLanguage(locale);
  return value[lang] ?? value.en;
}

/** Navigation options for relative sub-routes owned by a mounted plugin. */
export interface PluginNavigateOptions {
  replace?: boolean;
}

/** Props passed to a plugin tab or sub-route view component. */
export interface PluginViewProps {
  /** Extension id matching `[extension].id`. */
  pluginId: string;
  /** Relative sub-path inside the plugin mount (without leading slash, e.g. `""` or `"providers/new"`). */
  subPath: string;
  /** Extracted dynamic route segments (e.g. `{ id: "default" }` for `"providers/:id"`). */
  params: Readonly<Record<string, string>>;
  /** Navigate to another sub-path inside this plugin (`"models"`, `"providers/new"`, etc.). */
  navigate: (nextSubPath: string, options?: PluginNavigateOptions) => void;
}

/** Props passed to the optional right-side header slot inside the unified host PageFrame. */
export interface PluginHeaderProps {
  pluginId: string;
  activeTabId: string | null;
  subPath: string;
  navigate: (nextSubPath: string, options?: PluginNavigateOptions) => void;
}

/** One data-configured tab rendered by the host shell's `@learnwy/ui` `<Tabs>`. */
export interface PluginTabSpec {
  /** Stable tab identifier. */
  id: string;
  /** Localized tab label. */
  label: PluginText;
  /** Relative sub-path owned by this tab (defaults to `""` for the first tab, `id` for others). */
  path?: string;
  /** Tab body component. */
  render: ComponentType<PluginViewProps>;
}

/** One deep sub-route under the plugin mount (for example `"providers/:id"` or `"docs/:slug"`). */
export interface PluginRouteSpec {
  /** Relative route pattern (`:segment` captures into `params.segment`). */
  pattern: string;
  /** Parent tab highlighted while this route is active. */
  tabId?: string;
  /** Route body component. */
  render: ComponentType<PluginViewProps>;
}

/** Declarative specification of a same-tree React Boundary plugin. */
export interface LwyPluginSpec {
  /** Extension id matching `extension.toml`. */
  id: string;
  /** Optional page title override; defaults to the localized `/api/menu` title. */
  title?: PluginText;
  /** Optional subtitle displayed below the page title. */
  description?: PluginText;
  /** Optional plugin-level React provider wrapping both `headerActions` and the active view. */
  Provider?: ComponentType<{ children: ReactNode }>;
  /** Optional compact status or control slot aligned on the right of the PageFrame header. */
  headerActions?: ComponentType<PluginHeaderProps>;
  /** Data-driven tabs rendered with the host's unified underline `<Tabs>`. */
  tabs?: readonly PluginTabSpec[];
  /** Deep sub-routes rendered under the tab bar. */
  routes?: readonly PluginRouteSpec[];
  /** Single-view body when the plugin has no `tabs`. */
  component?: ComponentType<PluginViewProps>;
}

/** Branded plugin definition returned by {@link definePlugin}. */
export interface LwyPlugin extends LwyPluginSpec {
  readonly __lwyPluginVersion: 1;
}

/** Host->plugin and plugin->host event map on {@link PluginEventBus}. */
export interface PluginEventMap {
  'preferences.changed': { locale: Locale; mode: AppearanceMode; palette: string };
  'session.switched': { generation: number };
  'route.activated': { subPath: string };
  'menu.invalidate': Record<string, never>;
  'nav.badge': { badge: string | number | null };
  'toast.show': { title: string; description?: string };
  navigate: { to: string; replace?: boolean };
}

export type PluginEventType = keyof PluginEventMap;
