import type { PluginEventType, PluginNavigateOptions } from '#plugin-sdk/contracts';
import { type PluginEventBus, type PluginEventListener, useBusEvent } from '#plugin-sdk/events';
import { ApiSessionProvider, type ApiSession, PageStoreContext, type PageStore } from '@learnwy/ui';
import { createContext, type ReactNode, useContext } from 'react';

/** Runtime capabilities injected into a mounted same-tree Boundary plugin by the host shell. */
export interface PluginRuntime {
  /** Extension id matching `extension.toml`. */
  pluginId: string;
  /** Owning boundary id (for example `"work"` or `"self"`). */
  boundary?: string;
  /** Base route path owned by this plugin in the host router (for example `"/ext-app/fakemodel"`). */
  basePath: string;
  /** Active sub-path relative to `basePath` (without leading slash, e.g. `""` or `"models"`). */
  subPath: string;
  /** Active URL search parameters. */
  searchParams: URLSearchParams;
  /** Isolated scoped API session for this plugin. */
  apiSession: ApiSession;
  /** Per-extension KV store backed by `/api/ext/<id>/store/<key>`. */
  store: PageStore;
  /** Typed pub/sub bus between host and plugin. */
  events: PluginEventBus;
  /** Navigate to a relative sub-path within this plugin's route namespace. */
  navigate: (nextSubPath: string, options?: PluginNavigateOptions) => void;
  /** Emit a host toast notification. */
  notify: (title: string, description?: string) => void;
}

const PluginRuntimeContext = createContext<PluginRuntime | null>(null);

export interface PluginRuntimeProviderProps {
  runtime: PluginRuntime;
  children: ReactNode;
}

/**
 * Container AOP provider wrapping a mounted plugin with its scoped `ApiSession`, isolated
 * `PageStore`, relative routing helpers, and typed event bus.
 */
export function PluginRuntimeProvider({ runtime, children }: PluginRuntimeProviderProps) {
  return (
    <PluginRuntimeContext.Provider value={runtime}>
      <ApiSessionProvider session={runtime.apiSession}>
        <PageStoreContext.Provider value={runtime.store}>{children}</PageStoreContext.Provider>
      </ApiSessionProvider>
    </PluginRuntimeContext.Provider>
  );
}

/** Access the injected {@link PluginRuntime} inside any component of a mounted plugin. */
export function usePluginRuntime(): PluginRuntime {
  const ctx = useContext(PluginRuntimeContext);
  if (!ctx) {
    throw new Error('usePluginRuntime must be called inside a <PluginRuntimeProvider>.');
  }
  return ctx;
}

/** Optional reader returning `null` when rendered outside a plugin host container. */
export function useOptionalPluginRuntime(): PluginRuntime | null {
  return useContext(PluginRuntimeContext);
}

/** Subscribe to a typed host/plugin event on the active plugin runtime's event bus. */
export function usePluginEvent<K extends PluginEventType>(
  type: K,
  listener: PluginEventListener<K>,
): void {
  const { events } = usePluginRuntime();
  useBusEvent<K>(events, type, listener);
}
