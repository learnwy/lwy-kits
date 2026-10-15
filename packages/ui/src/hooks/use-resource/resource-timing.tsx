import { createContext, type ReactNode, useContext } from 'react';

/** How a measured read ended. */
export type ResourceOutcome = 'ok' | 'failed' | 'aborted';

/**
 * A page-load measurement that reads report to: `begin()` when a read starts, then the returned
 * function once with its outcome. The console's page timing (lwy arch/15) is one.
 */
export interface ResourceTiming {
  begin(): (outcome: ResourceOutcome) => void;
}

const ResourceTimingContext = createContext<ResourceTiming | null>(null);

/** Makes `timing` the measurement of every `useResource` read below it. */
export function ResourceTimingProvider({
  timing,
  children,
}: {
  timing: ResourceTiming | null;
  children: ReactNode;
}) {
  return <ResourceTimingContext.Provider value={timing}>{children}</ResourceTimingContext.Provider>;
}

/** The measurement reads report to, or `null` when nothing measures them. */
export function useResourceTiming(): ResourceTiming | null {
  return useContext(ResourceTimingContext);
}
