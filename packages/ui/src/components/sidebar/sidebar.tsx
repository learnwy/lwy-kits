// Sidebar — three-level collapsible nav (boundary group → section → page item). Data-driven
// from nav groups (shape mirrors /api/nav). Collapse state persisted; active section auto-opens.
// Proxied items render an external-link marker. Icon via <Icon>; no lucide import here.
import { useMemo } from 'react';
import { Icon } from '../icon';
import type { IconName } from '../icon';
import { useLocalStorage } from '../../hooks/use-local-storage';
import type { NavGroup, NavItem, SidebarProps } from './types';

const secKey = (boundary: string, section: string) => `${boundary}::${section}`;

export function Sidebar({ groups, activeId, activeBoundary, onSelect, footer }: SidebarProps) {
  const [collapsed, setCollapsed] = useLocalStorage<string[]>('lwy-nav-collapsed', []);
  const collapsedSet = useMemo(() => new Set(collapsed), [collapsed]);

  const activeSecKey = useMemo(() => {
    for (const g of groups) for (const it of g.items) {
      if (it.id === activeId && (!activeBoundary || activeBoundary === g.boundary) && it.section) return secKey(g.boundary, it.section);
    }
    return null;
  }, [groups, activeId, activeBoundary]);

  const toggle = (key: string) =>
    setCollapsed((prev) => (prev.includes(key) ? prev.filter((k) => k !== key) : [...prev, key]));

  return (
    <aside className="flex flex-col overflow-y-auto bg-sidebar text-sidebar-fg">
      <div className="flex items-center gap-2.5 px-[18px] pb-3.5 pt-[18px] text-[16px] font-bold tracking-tight text-white">
        <span className="grid h-[22px] w-[22px] place-items-center rounded-md bg-accent font-mono text-[13px] text-white">l</span>
        lwy console
      </div>
      {groups.map((g) => (
        <NavGroupView
          key={g.boundary}
          group={g}
          activeId={!activeBoundary || activeBoundary === g.boundary ? activeId : null}
          activeSecKey={activeSecKey}
          collapsedSet={collapsedSet}
          onToggle={toggle}
          onSelect={(item) => onSelect({ ...item, boundary: item.boundary ?? g.boundary })}
        />
      ))}
      {footer && <div className="mt-auto border-t border-white/10 p-3">{footer}</div>}
    </aside>
  );
}

function NavGroupView({ group, activeId, activeSecKey, collapsedSet, onToggle, onSelect }: {
  group: NavGroup; activeId: string | null; activeSecKey: string | null;
  collapsedSet: Set<string>; onToggle: (k: string) => void; onSelect: (it: NavItem) => void;
}) {
  // partition items into sectioned buckets (preserving order) + flat (proxied) items.
  const { sections, flat } = useMemo(() => {
    const secs: { name: string; items: NavItem[] }[] = [];
    const byName = new Map<string, { name: string; items: NavItem[] }>();
    const flatItems: NavItem[] = [];
    for (const it of group.items) {
      if (it.section) {
        let b = byName.get(it.section);
        if (!b) { b = { name: it.section, items: [] }; byName.set(it.section, b); secs.push(b); }
        b.items.push(it);
      } else flatItems.push(it);
    }
    return { sections: secs, flat: flatItems };
  }, [group]);

  return (
    <div className="px-2.5 py-1.5">
      <div className="px-2.5 pb-1.5 pt-2.5 text-[10.5px] font-semibold uppercase tracking-[.08em] text-sidebar-section">{group.label}</div>
      {sections.map((sec) => {
        const key = secKey(group.boundary, sec.name);
        const open = key === activeSecKey || !collapsedSet.has(key);
        return (
          <div key={sec.name}>
            <button type="button" aria-expanded={open} onClick={() => onToggle(key)} className="flex w-full cursor-pointer select-none items-center gap-2 rounded-[var(--radius-sm)] px-2.5 py-1.5 text-[12px] font-semibold uppercase tracking-wide text-sidebar-fg-dim hover:text-white focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent">
              <Icon name={open ? 'chevron-down' : 'chevron-right'} size={12} />
              <span>{sec.name}</span>
              <span className="ml-auto tabular-nums opacity-70">{sec.items.length}</span>
            </button>
            {open && (
              <div className="ml-3 flex flex-col gap-px border-l border-white/10 pl-1.5">
                {sec.items.map((it) => <ItemView key={it.id} item={it} active={it.id === activeId} onSelect={onSelect} />)}
              </div>
            )}
          </div>
        );
      })}
      {flat.map((it) => <ItemView key={it.id} item={it} active={it.id === activeId} onSelect={onSelect} />)}
    </div>
  );
}

function ItemView({ item, active, onSelect }: { item: NavItem; active: boolean; onSelect: (it: NavItem) => void }) {
  return (
    <button
      type="button"
      aria-current={active ? 'page' : undefined}
      onClick={() => onSelect(item)}
      className={`flex w-full cursor-pointer items-center gap-2.5 rounded-[var(--radius-sm)] px-[11px] py-2 text-left text-[13.5px] focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent ${active ? 'bg-[var(--sidebar-active-bg)] font-medium text-[var(--sidebar-active-fg)]' : 'text-sidebar-fg hover:bg-white/5 hover:text-white'}`}
    >
      <Icon name={(item.id as IconName)} size={14} className="opacity-85" />
      <span>{item.menu}</span>
      {item.proxied && <Icon name="external" size={11} className="ml-auto text-sidebar-fg-dim" />}
    </button>
  );
}
