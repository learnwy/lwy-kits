// Card family — StatCard / SectionCard / ItemCard / Empty. Panels read theme tokens.
import type { ReactNode } from 'react';

const PANEL = 'bg-panel border border-border rounded-[var(--radius)] shadow-[var(--shadow)]';

export function StatCard({
  label,
  value,
  sub,
}: {
  label: string;
  value: ReactNode;
  sub?: ReactNode;
}) {
  return (
    <div className={`${PANEL} px-[18px] py-4`}>
      <h3 className="m-0 mb-1 text-[13px] font-medium text-fg-muted">{label}</h3>
      <div className="text-[27px] font-bold tracking-tight tabular-nums">{value}</div>
      {sub != null && <div className="mt-0.5 text-[12px] text-fg-dim">{sub}</div>}
    </div>
  );
}

export function SectionCard({
  title,
  count,
  children,
}: {
  title: ReactNode;
  count?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section className={`${PANEL} mb-4 overflow-hidden`}>
      <header className="flex items-center gap-2.5 border-b border-border px-[18px] py-3.5 text-[14px] font-semibold">
        {title}
        {count != null && (
          <span className="text-[12px] font-normal text-fg-dim tabular-nums">{count}</span>
        )}
      </header>
      <div className="px-[18px] py-4">{children}</div>
    </section>
  );
}

export function ItemCard({
  name,
  description,
  tag,
  onClick,
}: {
  name: ReactNode;
  description?: ReactNode;
  tag?: ReactNode;
  onClick?: () => void;
}) {
  const clickable = onClick
    ? 'cursor-pointer transition-colors hover:border-accent hover:bg-accent-soft'
    : '';
  return (
    <div
      onClick={onClick}
      className={`rounded-[var(--radius-sm)] border border-border bg-panel-2 px-3 py-[11px] ${clickable}`}
    >
      <div className="break-words font-mono text-[12.5px] font-medium">
        {name}
        {tag != null && (
          <span className="ml-[7px] rounded-full bg-accent-soft px-2 py-0.5 text-[9.5px] text-accent">
            {tag}
          </span>
        )}
      </div>
      {description != null && (
        <div className="mt-1 line-clamp-3 text-[12px] text-fg-muted">{description}</div>
      )}
    </div>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <div className="py-2 text-[13px] italic text-fg-dim">{children}</div>;
}
