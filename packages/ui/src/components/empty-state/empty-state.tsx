import type { ReactNode } from 'react';
import { Icon, type IconName } from '#ui/components/icon';

/** Props for {@link EmptyState}. */
export interface EmptyStateProps {
  /** Optional semantic icon displayed above the heading. */
  icon?: IconName;
  /** Primary empty-state headline. */
  title: ReactNode;
  /** Optional explanatory copy below the headline. */
  description?: ReactNode;
  /** Optional primary or secondary call-to-action node. */
  action?: ReactNode;
  /** Optional extra layout classes. */
  className?: string;
}

/**
 * Rich centered empty-state card with an optional semantic icon, title, explanatory copy, and
 * call-to-action slot. Complements compact `<Empty>` text lines for full section/page placeholders.
 */
export function EmptyState({ icon, title, description, action, className = '' }: EmptyStateProps) {
  return (
    <div
      role="status"
      className={`flex flex-col items-center justify-center gap-2 rounded-[var(--radius-xl)] border border-dashed border-border bg-panel-2/50 px-6 py-8 text-center${className ? ` ${className}` : ''}`}
    >
      {icon && (
        <span className="flex h-10 w-10 items-center justify-center rounded-[var(--radius)] bg-panel text-fg-muted shadow-[var(--shadow)]">
          <Icon name={icon} size={20} />
        </span>
      )}
      <p className="m-0 font-semibold text-fg text-fs-heading">{title}</p>
      {description != null && <p className="m-0 max-w-md text-fg-muted text-fs-4">{description}</p>}
      {action != null && <div className="mt-2 flex flex-wrap justify-center gap-2">{action}</div>}
    </div>
  );
}
