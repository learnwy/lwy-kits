import type { LwyPlugin, PluginTabSpec, PluginViewProps } from '#plugin-sdk/contracts';
import type { ComponentType } from 'react';

export interface MatchedPluginView {
  activeTabId: string | null;
  Component: ComponentType<PluginViewProps> | null;
  params: Readonly<Record<string, string>>;
}

function normalizeSegmentPath(raw: string): string {
  return raw.replace(/^\/+|\/+$/g, '');
}

/** Canonical relative sub-path for a tab (`""` for the first tab unless overridden, `tab.id` otherwise). */
export function tabSubPath(tab: PluginTabSpec, index: number): string {
  if (tab.path !== undefined) return normalizeSegmentPath(tab.path);
  return index === 0 ? '' : normalizeSegmentPath(tab.id);
}

/** Match a pattern like `"providers/:id"` against `"providers/openai"`, returning extracted params or `null`. */
export function matchRoutePattern(pattern: string, subPath: string): Record<string, string> | null {
  const normPattern = normalizeSegmentPath(pattern);
  const normPath = normalizeSegmentPath(subPath);
  if (normPattern === '' && normPath === '') return {};
  if (normPattern === '' || normPath === '') return null;
  const patParts = normPattern.split('/');
  const pathParts = normPath.split('/');
  if (patParts.length !== pathParts.length) return null;
  const params: Record<string, string> = {};
  for (let i = 0; i < patParts.length; i += 1) {
    const pat = patParts[i];
    const actual = pathParts[i];
    if (pat === undefined || actual === undefined) return null;
    if (pat.startsWith(':')) {
      params[pat.slice(1)] = decodeURIComponent(actual);
    } else if (pat !== actual) {
      return null;
    }
  }
  return params;
}

/**
 * Resolve the active tab and view component for a plugin given its current relative `subPath`
 * and optional `?tab=<id>` query parameter.
 */
export function matchPluginView(
  plugin: LwyPlugin,
  rawSubPath: string,
  searchParams?: URLSearchParams,
): MatchedPluginView {
  const subPath = normalizeSegmentPath(rawSubPath);
  const tabs = plugin.tabs ?? [];

  if (plugin.routes) {
    for (const route of plugin.routes) {
      const matched = matchRoutePattern(route.pattern, subPath);
      if (matched !== null) {
        const fallbackTab =
          route.tabId ??
          tabs.find((tab, idx) => {
            const p = tabSubPath(tab, idx);
            return p !== '' && (subPath === p || subPath.startsWith(`${p}/`));
          })?.id ??
          tabs[0]?.id ??
          null;
        return {
          activeTabId: fallbackTab,
          Component: route.render,
          params: matched,
        };
      }
    }
  }

  if (tabs.length > 0) {
    const queryTab = searchParams?.get('tab');
    if (subPath === '' && queryTab) {
      const byQuery = tabs.find((tab) => tab.id === queryTab);
      if (byQuery) {
        return { activeTabId: byQuery.id, Component: byQuery.render, params: {} };
      }
    }
    const exactTab = tabs.find((tab, idx) => tabSubPath(tab, idx) === subPath);
    if (exactTab) {
      return { activeTabId: exactTab.id, Component: exactTab.render, params: {} };
    }
    const prefixTab = tabs.find((tab, idx) => {
      const p = tabSubPath(tab, idx);
      return p !== '' && subPath.startsWith(`${p}/`);
    });
    if (prefixTab) {
      return { activeTabId: prefixTab.id, Component: prefixTab.render, params: {} };
    }
    const first = tabs[0];
    if (first) {
      return { activeTabId: first.id, Component: first.render, params: {} };
    }
  }

  return {
    activeTabId: null,
    Component: plugin.component ?? null,
    params: {},
  };
}
