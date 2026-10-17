import type { ReactNode } from 'react';
import type { Resource } from '../../hooks/use-resource';

export interface ResourceStatusProps<T> {
  /** The read to show, as `useResource` returns it. */
  resource: Resource<T>;
  /** The view of the data; it stays while a refetch runs or after a refetch failed. */
  children: (data: T) => ReactNode;
  /** Shown when the read answered with nothing (see `isEmpty`) or reads nothing (`path` null). */
  empty?: ReactNode;
  /** Whether an answer counts as empty; `null` and an empty array do by default. */
  isEmpty?: (data: T) => boolean;
  /** Replaces the default loading line while the first answer is in flight. */
  loading?: ReactNode;
  /**
   * The data view takes the rest of its flex column (`flex min-h-0 flex-1 flex-col`) instead of
   * its content height, so a pane inside it (a `SplitPage`, a scrolling list) keeps a bounded
   * height and scrolls on its own. Use it whenever the status sits in a flex height chain.
   */
  fill?: boolean;
}
