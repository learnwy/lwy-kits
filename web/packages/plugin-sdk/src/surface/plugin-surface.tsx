import {
  type LwyPlugin,
  type PluginNavigateOptions,
  resolvePluginText,
} from '#plugin-sdk/contracts';
import { createPluginEventBus } from '#plugin-sdk/events';
import { PluginRuntimeProvider, usePluginRuntime } from '#plugin-sdk/runtime';
import { ApiSession, ErrorBoundary, PageHeader, Tabs, useLocale } from '@learnwy/ui';
import { Fragment, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { matchPluginView, tabSubPath } from './route-matcher';

export interface PluginSurfaceProps {
  /** Declarative plugin definition returned by `definePlugin`. */
  plugin: LwyPlugin;
  /** Fallback title from `/api/menu` when `plugin.title` is omitted. */
  fallbackTitle?: string;
  /** Callback invoked when a render error is caught inside the plugin's boundary. */
  onRenderError?: () => void;
}

function resetNearestScrollContainers(anchor: HTMLElement | null) {
  let cursor: HTMLElement | null = anchor;
  while (cursor) {
    if (cursor.scrollTop > 0) cursor.scrollTop = 0;
    cursor = cursor.parentElement;
  }
  if (typeof window !== 'undefined' && window.scrollY > 0) {
    window.scrollTo({ top: 0 });
  }
}

/**
 * Renders a {@link LwyPlugin} inside the host shell's unified PageHeader + underline Tabs layout
 * with container-level ErrorBoundary isolation and scroll-to-top restoration.
 */
export function PluginSurface({ plugin, fallbackTitle, onRenderError }: PluginSurfaceProps) {
  const runtime = usePluginRuntime();
  const locale = useLocale();
  const rootRef = useRef<HTMLDivElement>(null);

  const matched = useMemo(
    () => matchPluginView(plugin, runtime.subPath, runtime.searchParams),
    [plugin, runtime.subPath, runtime.searchParams],
  );

  // biome-ignore lint/correctness/useExhaustiveDependencies: subPath and activeTabId intentionally trigger scroll reset on tab/route navigation
  useEffect(() => {
    resetNearestScrollContainers(rootRef.current);
  }, [runtime.subPath, matched.activeTabId]);

  const titleNode = resolvePluginText(plugin.title, locale) ?? fallbackTitle ?? plugin.id;
  const descriptionNode = resolvePluginText(plugin.description, locale);
  const HeaderActions = plugin.headerActions;
  const Wrapper = plugin.Provider ?? Fragment;
  const ActiveComponent = matched.Component;
  const tabs = plugin.tabs ?? [];

  const tabItems = useMemo(
    () =>
      tabs.map((tab) => ({
        id: tab.id,
        label: resolvePluginText(tab.label, locale) ?? tab.id,
      })),
    [tabs, locale],
  );

  const handleSelectTab = (tabId: string) => {
    const idx = tabs.findIndex((t) => t.id === tabId);
    if (idx < 0) return;
    const targetTab = tabs[idx];
    if (!targetTab) return;
    const nextPath = tabSubPath(targetTab, idx);
    resetNearestScrollContainers(rootRef.current);
    runtime.navigate(nextPath);
  };

  const viewNode = ActiveComponent ? (
    <ErrorBoundary key={`${runtime.pluginId}:${runtime.subPath}`} onError={onRenderError}>
      <ActiveComponent
        pluginId={plugin.id}
        subPath={runtime.subPath}
        params={matched.params}
        navigate={runtime.navigate}
      />
    </ErrorBoundary>
  ) : null;

  return (
    <Wrapper>
      <div
        ref={rootRef}
        className="lwy-page-frame relative flex h-full min-h-0 flex-col"
        data-page-tabs={tabs.length > 0 ? '' : undefined}
        data-plugin-id={plugin.id}
      >
        <PageHeader
          title={titleNode}
          subtitle={descriptionNode}
          actions={
            HeaderActions ? (
              <HeaderActions
                pluginId={plugin.id}
                activeTabId={matched.activeTabId}
                subPath={runtime.subPath}
                navigate={runtime.navigate}
              />
            ) : undefined
          }
        />
        <div className="flex min-h-0 flex-1 flex-col">
          {tabs.length > 0 && matched.activeTabId ? (
            <Tabs
              label={typeof titleNode === 'string' ? titleNode : plugin.id}
              items={tabItems}
              active={matched.activeTabId}
              onSelect={handleSelectTab}
              listClassName="lwy-page-tabs"
              panelClassName="flex min-h-0 flex-1 flex-col"
            >
              {viewNode}
            </Tabs>
          ) : (
            viewNode
          )}
        </div>
      </div>
    </Wrapper>
  );
}

export interface StandalonePluginHarnessProps {
  plugin: LwyPlugin;
  initialSubPath?: string;
}

/**
 * Lightweight standalone harness for running or testing a `definePlugin(...)` package outside
 * the main `apps/lwy` host shell (for example in unit tests or standalone `vite dev`).
 */
export function StandalonePluginHarness({
  plugin,
  initialSubPath = '',
}: StandalonePluginHarnessProps) {
  const [subPath, setSubPath] = useState(initialSubPath);
  const [events] = useState(createPluginEventBus);
  const [memoryStore] = useState(() => {
    const map = new Map<string, unknown>();
    return {
      get: async (key: string) => map.get(key),
      set: async (key: string, value: unknown) => {
        map.set(key, value);
      },
      delete: async (key: string) => {
        map.delete(key);
      },
    };
  });
  const [apiSession] = useState(
    () =>
      new ApiSession(
        '',
        () => {
          /* standalone harness does not persist token */
        },
        // biome-ignore lint/plugin: standalone dev harness transport fallback
        (...args) => fetch(...args),
      ),
  );

  const navigate = useCallback((next: string, _opts?: PluginNavigateOptions) => {
    setSubPath(next.replace(/^\/+|\/+$/g, ''));
  }, []);

  const runtime = useMemo(
    () => ({
      pluginId: plugin.id,
      basePath: `/${plugin.id}`,
      subPath,
      searchParams: new URLSearchParams(),
      apiSession,
      store: memoryStore,
      events,
      navigate,
      notify: (title: string, description?: string) => {
        events.emit('toast.show', { title, description });
      },
    }),
    [apiSession, events, memoryStore, navigate, plugin.id, subPath],
  );

  return (
    <div className="mx-auto max-w-7xl p-4 lg:p-6">
      <PluginRuntimeProvider runtime={runtime}>
        <PluginSurface plugin={plugin} />
      </PluginRuntimeProvider>
    </div>
  );
}
