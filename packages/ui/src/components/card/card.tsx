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
      <h3 className="m-0 mb-1 text-fs-4 font-medium text-fg-muted">{label}</h3>
      <div className="text-[27px] font-bold tracking-tight tabular-nums">{value}</div>
      {sub != null && <div className="mt-0.5 text-fs-3 text-fg-dim">{sub}</div>}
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
  // `shrink-0`: in a page frame's flex column a clipping box would otherwise shrink below its
  // content (its automatic minimum height is 0) and cut it off instead of letting the page scroll.
  return (
    <section className={`${PANEL} mb-4 shrink-0 overflow-hidden`}>
      <header className="flex items-center gap-2.5 border-b border-border px-[18px] py-3.5 text-[14px] font-semibold">
        {title}
        {count != null && (
          <span className="text-fs-3 font-normal text-fg-dim tabular-nums">{count}</span>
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
  const card = 'rounded-[var(--radius-sm)] border border-border bg-panel-2 px-3 py-[11px]';
  // Phrasing content only, so the same markup is valid inside a button. The description's
  // line-clamp sets display: -webkit-box, which is block-level; adding `block` would undo it.
  const content = (
    <>
      <span className="block break-words font-mono text-[12.5px] font-medium">
        {name}
        {tag != null && (
          <span className="ml-[7px] rounded-full bg-accent-soft px-2 py-0.5 text-[9.5px] text-accent">
            {tag}
          </span>
        )}
      </span>
      {description != null && (
        <span className="mt-1 line-clamp-3 text-fs-3 text-fg-muted">{description}</span>
      )}
    </>
  );
  if (!onClick) return <div className={card}>{content}</div>;
  // A clickable card is a native button: focusable, named by its content, activated by Enter
  // and Space.
  return (
    <button
      type="button"
      onClick={onClick}
      className={`${card} block w-full cursor-pointer text-left transition-colors hover:border-accent hover:bg-accent-soft focus-visible:border-accent`}
    >
      {content}
    </button>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <div className="py-2 text-fs-4 italic text-fg-dim">{children}</div>;
}
