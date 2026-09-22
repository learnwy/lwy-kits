import { useState } from 'react';
import { Icon, Icons } from '../icon';
import type { NavItem, SidebarProps } from './types';

const identity = (text: string) => text;

export function Sidebar({ groups, activeId, activeBoundary, onSelect, footer, label = identity }: SidebarProps) {
  return (
    <aside className="lwy-sidebar">
      <div className="lwy-brand"><span><Icon name={Icons.Command} size={21} /></span><strong>lwy</strong><small>{label('Workspace')}</small></div>
      <div className="lwy-sidebar-groups">
        {groups.map(group => <section key={group.boundary} className="lwy-nav-group" aria-label={label(group.label)}>
          <div className="lwy-nav-group-label">{label(group.label)}</div>
          {group.items.map(item => <NavigationItem key={item.id} item={item}
            activeId={!activeBoundary || group.boundary === activeBoundary ? activeId : null}
            label={label} onSelect={selected => onSelect({ ...selected, boundary: selected.boundary ?? group.boundary })} />)}
        </section>)}
      </div>
      {footer && <div className="lwy-sidebar-footer">{footer}</div>}
    </aside>
  );
}

function NavigationItem({ item, activeId, onSelect, label }: {
  item: NavItem; activeId: string | null; onSelect: (item: NavItem) => void; label: (text: string) => string;
}) {
  const [expanded, setExpanded] = useState(true);
  const activeChild = item.children?.some(child => child.id === activeId);
  const open = expanded;
  const active = item.id === activeId;
  return <div className="lwy-nav-item-group">
    <div className={`lwy-nav-row ${active ? 'is-active' : ''} ${activeChild ? 'has-active-child' : ''}`}>
      <button type="button" aria-current={active ? 'page' : undefined} onClick={() => onSelect(item)}>
        <Icon name={item.icon ?? Icons.Feature} size={17} /><span>{label(item.menu)}</span>
        {item.proxied && <Icon name={Icons.External} size={12} />}
      </button>
      {item.children?.length ? <button className="lwy-nav-expander" type="button" aria-label={label('Toggle') + ' ' + label(item.menu)} aria-expanded={open} onClick={() => setExpanded(!open)}>
        <Icon name={open ? Icons.ChevronDown : Icons.ChevronRight} size={13} />
      </button> : null}
    </div>
    {open && item.children?.length ? <div className="lwy-nav-children">
      {item.children.map(child => <NavigationItem key={child.id} item={child} activeId={activeId} onSelect={onSelect} label={label} />)}
    </div> : null}
  </div>;
}
