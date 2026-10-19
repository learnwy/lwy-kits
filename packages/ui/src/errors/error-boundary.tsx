import { Component, type ReactNode } from 'react';
import { useI18n } from '#ui/hooks/use-i18n';
import { errorBoundaryMessages } from './error-boundary.strings';

export interface ErrorBoundaryProps {
  children: ReactNode;
  /** What to show instead of the failed subtree; the kit's notice when absent. */
  fallback?: (retry: () => void) => ReactNode;
  /**
   * Called once per caught render failure, for a report (`reportClientError('render')`). The
   * error stays in the page: a report carries its kind, never its message or stack.
   */
  onError?: (error: unknown) => void;
}

class RenderBoundary extends Component<
  {
    children: ReactNode;
    fallback: (retry: () => void) => ReactNode;
    onError?: (e: unknown) => void;
  },
  { failed: boolean }
> {
  state = { failed: false };
  static getDerivedStateFromError() {
    return { failed: true };
  }
  componentDidCatch(error: unknown) {
    this.props.onError?.(error);
  }
  render() {
    return this.state.failed
      ? this.props.fallback(() => this.setState({ failed: false }))
      : this.props.children;
  }
}

/** The kit's fallback: a short notice, worded from its catalog, with a retry. */
export function ErrorFallback({ retry }: { retry: () => void }) {
  const { t } = useI18n(errorBoundaryMessages);
  return (
    <div className="page-failure px-[18px] py-4" role="alert">
      <h2 className="m-0 mb-1 text-[14px] font-semibold">{t('This page is unavailable.')}</h2>
      <p className="m-0 mb-3 text-fs-4 text-fg-muted">
        {t('This page could not be displayed. Your other tools are still available.')}
      </p>
      <button
        type="button"
        className="rounded-[var(--radius)] border border-border bg-panel px-3 py-1 text-fs-4"
        onClick={retry}
      >
        {t('Try again')}
      </button>
    </div>
  );
}

/**
 * Catches a render failure below it and shows `fallback` (the kit's notice by default) until
 * retried. Key it by page so navigating away starts over.
 */
export function ErrorBoundary({ children, fallback, onError }: ErrorBoundaryProps) {
  return (
    <RenderBoundary
      fallback={fallback ?? ((retry) => <ErrorFallback retry={retry} />)}
      onError={onError}
    >
      {children}
    </RenderBoundary>
  );
}
