// ResourceStatus — the one view of a `useResource` read's states, so a page never hand-rolls
// loading, failure, empty, and stale handling: a polite loading line until the first answer, a
// failure as an alert with its catalog sentence and Retry (which calls `refetch`), the empty view,
// and the data, marked "May be out of date" while it is an earlier answer. A failed refetch over
// data keeps the data and adds the alert above it. `fill` lets the data sit in a flex height chain
// (a SplitPage or a scrolling pane), so a pane inside it still scrolls on its own.
import { useI18n } from '#ui/hooks/use-i18n';
import { Button } from '#ui/components/button';
import { Notice } from '#ui/components/notice';
import { resourceStatusMessages } from './resource-status.strings';
import type { ResourceStatusProps } from './types';

const defaultIsEmpty = (data: unknown) => Array.isArray(data) && data.length === 0;

export function ResourceStatus<T>({
  resource,
  children,
  empty,
  isEmpty = defaultIsEmpty,
  loading,
  fill = false,
}: ResourceStatusProps<T>) {
  const { t } = useI18n(resourceStatusMessages);
  const { data, error, stale, refetch } = resource;
  const emptyView = empty ?? (
    <p className="m-0 text-fs-3 text-fg-dim">{t('resourceStatus.empty')}</p>
  );
  const failure = error !== null && (
    <Notice tone="crit" title={error}>
      <Button size="sm" onClick={refetch}>
        {t('resourceStatus.retry')}
      </Button>
    </Notice>
  );
  if (data === null) {
    if (failure) return failure;
    if (resource.loading) {
      return (
        <>
          {loading ?? (
            <p role="status" className="m-0 text-fs-3 text-fg-dim">
              {t('resourceStatus.loading')}
            </p>
          )}
        </>
      );
    }
    return <>{emptyView}</>;
  }
  return (
    <div
      className={fill ? 'flex min-h-0 flex-1 flex-col gap-2' : 'flex flex-col gap-2'}
      aria-busy={resource.loading || undefined}
    >
      {failure}
      {stale && (
        <p role="status" className="m-0 text-fs-2 text-fg-dim" data-stale="">
          {t('resourceStatus.stale')}
        </p>
      )}
      {isEmpty(data) ? emptyView : children(data)}
    </div>
  );
}
