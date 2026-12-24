import type { PageHeaderProps } from './types';

/**
 * The heading a page shares with every other page: the title, an optional line under it, and
 * controls beside it. A page never names itself differently from its navigation entry.
 */
export function PageHeader({ title, subtitle, actions }: PageHeaderProps) {
  return (
    <div className="mb-4 flex min-w-0 flex-wrap items-center gap-3">
      <div className="min-w-0 flex-auto">
        <h1 className="text-fs-display-sm leading-tight font-semibold tracking-tight">{title}</h1>
        {subtitle && <p className="mt-1 text-fs-4 text-fg-dim">{subtitle}</p>}
      </div>
      {actions && (
        <div className="ml-auto flex min-w-0 flex-wrap items-center justify-end gap-2">
          {actions}
        </div>
      )}
    </div>
  );
}
