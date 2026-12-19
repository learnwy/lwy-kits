import type { MenuItem } from '@learnwy/host';
import { useEffect, useId, useState } from 'react';
import { Icon, Icons, type IconName } from '#ui/components/icon';
import { activeSidebarItem, sidebarMenu } from './menu-groups';
import type { SidebarGroup, SidebarItem, SidebarProps } from './types';

const identity = (text: string) => text;

/**
 * The workspace sidebar: menu group → item, the same two levels the Apple shell shows, drawn
 * from the served menu in its order (see `sidebarMenu`); the group holding the active route
 * opens, the others start collapsed.
 */
export function Sidebar({
  menu,
  locale,
  groupTitle,
  itemHref,
  activeId,
  activeBoundary,
  onSelect,
  footer,
  label = identity,
}: SidebarProps) {
  const groups = sidebarMenu(menu, { locale, groupTitle, itemHref });
  const active = activeSidebarItem(groups, activeId, activeBoundary);
  return (
    <aside className="lwy-sidebar">
      <div className="lwy-brand">
        <span>
          <Icon name={Icons.Command} size={21} />
        </span>
        <strong>lwy</strong>
        <small>{label('Your everyday workspace')}</small>
      </div>
      <div className="lwy-sidebar-groups">
        {groups.map((group) => (
          <NavigationSection
            key={group.key}
            group={group}
            active={active}
            label={label}
            onSelect={onSelect}
          />
        ))}
      </div>
      {footer && <div className="lwy-sidebar-footer">{footer}</div>}
    </aside>
  );
}

function NavigationSection({
  group,
  active,
  onSelect,
  label,
}: {
  group: SidebarGroup;
  active: SidebarItem | undefined;
  onSelect: (item: MenuItem) => void;
  label: (text: string) => string;
}) {
  const containsActive = group.items.some((entry) => entry === active);
  const [expanded, setExpanded] = useState(containsActive);
  const panelId = useId();
  useEffect(() => {
    if (containsActive) setExpanded(true);
  }, [containsActive]);

  return (
    <section className="lwy-nav-group" aria-label={label(group.title)}>
      <Disclosure
        title={group.title}
        icon={group.icon}
        expanded={expanded}
        panelId={panelId}
        onToggle={() => setExpanded(!expanded)}
        label={label}
      />
      <div id={panelId} className="lwy-nav-section-items" hidden={!expanded}>
        {group.items.map((entry) => (
          <NavigationItem
            key={`${entry.item.boundary}:${entry.item.id}`}
            entry={entry}
            isActive={entry === active}
            onSelect={onSelect}
            label={label}
          />
        ))}
      </div>
    </section>
  );
}

function Disclosure({
  title,
  icon,
  expanded,
  panelId,
  onToggle,
  label,
}: {
  title: string;
  icon: IconName;
  expanded: boolean;
  panelId: string;
  onToggle: () => void;
  label: (text: string) => string;
}) {
  return (
    <div className="lwy-nav-row lwy-nav-disclosure">
      <button
        type="button"
        aria-label={`${label('Toggle')} ${label(title)}`}
        aria-expanded={expanded}
        aria-controls={panelId}
        onClick={onToggle}
      >
        <Icon name={icon} size={17} />
        <span>{label(title)}</span>
        <Icon name={expanded ? Icons.ChevronDown : Icons.ChevronRight} size={13} />
      </button>
    </div>
  );
}

function NavigationItem({
  entry,
  isActive,
  onSelect,
  label,
}: {
  entry: SidebarItem;
  isActive: boolean;
  onSelect: (item: MenuItem) => void;
  label: (text: string) => string;
}) {
  const { item } = entry;
  const current = isActive ? 'page' : undefined;
  const content = (
    <>
      <Icon name={entry.icon} size={17} />
      <span>{label(entry.title)}</span>
      {item.badge && <small className="lwy-nav-badge">{label(item.badge)}</small>}
      {!item.route && <Icon name={Icons.External} size={12} />}
    </>
  );
  return (
    <div className="lwy-nav-item-group">
      <div className={`lwy-nav-row ${isActive ? 'is-active' : ''}`}>
        {entry.href !== undefined ? (
          <a
            href={entry.href}
            aria-current={current}
            onClick={(e) => {
              if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
              e.preventDefault();
              onSelect(item);
            }}
          >
            {content}
          </a>
        ) : (
          <button type="button" aria-current={current} onClick={() => onSelect(item)}>
            {content}
          </button>
        )}
      </div>
    </div>
  );
}
