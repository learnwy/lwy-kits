import { useEffect, useId, useState } from 'react';
import { Icon, Icons, type IconName } from '#ui/components/icon';
import { activeMenuItem, asMenuItem, menuGroups } from './menu-groups';
import type { MenuGroup, MenuItem, NavItem, SidebarProps } from './types';

const identity = (text: string) => text;

/**
 * The workspace sidebar: menu group → item, the same two levels the Apple shell shows. Items of
 * every boundary join the catalog group they declare (see `menuGroups`); the group holding the
 * active route opens, the others start collapsed.
 */
export function Sidebar({
  groups,
  groupOrder,
  activeId,
  activeBoundary,
  onSelect,
  footer,
  label = identity,
}: SidebarProps) {
  const menus = menuGroups(groups, groupOrder);
  const active = activeMenuItem(menus, activeId, activeBoundary);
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
        {menus.map((menu) => (
          <NavigationSection
            key={menu.id}
            menu={menu}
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
  menu,
  active,
  onSelect,
  label,
}: {
  menu: MenuGroup;
  active: MenuItem | undefined;
  onSelect: (item: NavItem) => void;
  label: (text: string) => string;
}) {
  const containsActive = menu.items.some((item) => contains(item, active));
  const [expanded, setExpanded] = useState(containsActive);
  const panelId = useId();
  useEffect(() => {
    if (containsActive) setExpanded(true);
  }, [containsActive]);

  return (
    <section className="lwy-nav-group" aria-label={label(menu.title)}>
      <Disclosure
        title={menu.title}
        icon={menu.icon}
        expanded={expanded}
        panelId={panelId}
        onToggle={() => setExpanded(!expanded)}
        label={label}
      />
      <div id={panelId} className="lwy-nav-section-items" hidden={!expanded}>
        {menu.items.map((item) => (
          <NavigationItem
            key={`${item.boundary}:${item.id}`}
            item={item}
            active={active}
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
  item,
  active,
  onSelect,
  label,
}: {
  item: MenuItem;
  active: MenuItem | undefined;
  onSelect: (item: NavItem) => void;
  label: (text: string) => string;
}) {
  const children = (item.children ?? []).map((child) => asMenuItem(child, item.boundary));
  const isActive = same(item, active);
  const activeChild = children.some((child) => contains(child, active));
  const shouldOpen = isActive || activeChild;
  const [expanded, setExpanded] = useState(shouldOpen);
  const panelId = useId();
  useEffect(() => {
    setExpanded(shouldOpen);
  }, [shouldOpen]);
  return (
    <div className="lwy-nav-item-group">
      <div
        className={`lwy-nav-row ${isActive ? 'is-active' : ''} ${activeChild ? 'has-active-child' : ''}`}
      >
        <button
          type="button"
          aria-current={isActive ? 'page' : undefined}
          onClick={() => onSelect(item)}
        >
          <Icon name={item.icon ?? Icons.Feature} size={17} />
          <span>{label(item.menu)}</span>
          {item.badge && <small className="lwy-nav-badge">{label(item.badge)}</small>}
          {item.proxied && <Icon name={Icons.External} size={12} />}
        </button>
        {children.length ? (
          <button
            className="lwy-nav-expander"
            type="button"
            aria-label={`${label('Toggle')} ${label(item.menu)}`}
            aria-expanded={expanded}
            aria-controls={panelId}
            onClick={() => setExpanded(!expanded)}
          >
            <Icon name={expanded ? Icons.ChevronDown : Icons.ChevronRight} size={13} />
          </button>
        ) : null}
      </div>
      {children.length ? (
        <div id={panelId} className="lwy-nav-children" hidden={!expanded}>
          {children.map((child) => (
            <NavigationItem
              key={child.id}
              item={child}
              active={active}
              onSelect={onSelect}
              label={label}
            />
          ))}
        </div>
      ) : null}
    </div>
  );
}

function same(item: MenuItem, active: MenuItem | undefined): boolean {
  return !!active && item.id === active.id && item.boundary === active.boundary;
}

function contains(item: MenuItem, active: MenuItem | undefined): boolean {
  return (
    same(item, active) ||
    (item.children ?? []).some((child) => contains(asMenuItem(child, item.boundary), active))
  );
}
