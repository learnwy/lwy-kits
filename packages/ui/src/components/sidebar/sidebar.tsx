import { useEffect, useId, useState } from 'react';
import { Icon, Icons, type IconName } from '../icon';
import type { NavGroup, NavItem, SidebarProps } from './types';
import { navigationSections, type NavigationSection as Section } from './navigation-sections';
import { boundaryIcon, sectionIcon } from './navigation-icons';

const identity = (text: string) => text;

export function Sidebar({
  groups,
  activeId,
  activeBoundary,
  onSelect,
  footer,
  label = identity,
}: SidebarProps) {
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
          <NavigationBoundary
            key={group.boundary}
            group={group}
            activeId={activeId}
            activeBoundary={activeBoundary}
            label={label}
            onSelect={onSelect}
          />
        ))}
      </div>
      {footer && <div className="lwy-sidebar-footer">{footer}</div>}
    </aside>
  );
}

function NavigationBoundary({
  group,
  activeId,
  activeBoundary,
  onSelect,
  label,
}: {
  group: NavGroup;
  activeId: string | null;
  activeBoundary?: string;
  onSelect: (item: NavItem) => void;
  label: (text: string) => string;
}) {
  const scopedActiveId = !activeBoundary || group.boundary === activeBoundary ? activeId : null;
  const active =
    group.boundary === activeBoundary ||
    group.items.some((item) => containsActiveItem(item, scopedActiveId));
  const [expanded, setExpanded] = useState(active);
  const panelId = useId();
  useEffect(() => {
    if (active) setExpanded(true);
  }, [active, activeId]);
  const select = (item: NavItem) =>
    onSelect({ ...item, boundary: item.boundary ?? group.boundary });

  return (
    <section className="lwy-nav-group" aria-label={label(group.label)}>
      <Disclosure
        title={group.label}
        icon={boundaryIcon(group)}
        expanded={expanded}
        panelId={panelId}
        onToggle={() => setExpanded(!expanded)}
        label={label}
      />
      <div id={panelId} className="lwy-nav-boundary-items" hidden={!expanded}>
        {navigationSections(group).map((section) =>
          usesItemDisclosures(group, section) ? (
            <div key={section.title} className="lwy-nav-direct-items">
              {section.items.map((item) => (
                <NavigationItem
                  key={item.id}
                  item={item}
                  activeId={scopedActiveId}
                  label={label}
                  onSelect={select}
                />
              ))}
            </div>
          ) : (
            <NavigationSection
              key={section.title}
              title={section.title}
              items={section.items}
              activeId={scopedActiveId}
              label={label}
              onSelect={select}
            />
          ),
        )}
      </div>
    </section>
  );
}

function usesItemDisclosures(group: NavGroup, section: Section): boolean {
  if (section.title === group.label) return true;
  const item = section.items[0];
  return section.items.length === 1 && item.menu === section.title && !!item.children?.length;
}

function NavigationSection({
  title,
  items,
  activeId,
  onSelect,
  label,
}: {
  title: string;
  items: NavItem[];
  activeId: string | null;
  onSelect: (item: NavItem) => void;
  label: (text: string) => string;
}) {
  const active = items.some((item) => containsActiveItem(item, activeId));
  const [expanded, setExpanded] = useState(active);
  const panelId = useId();
  useEffect(() => {
    if (active) setExpanded(true);
  }, [active, activeId]);

  return (
    <div className="lwy-nav-section" role="group" aria-label={label(title)}>
      <Disclosure
        title={title}
        icon={sectionIcon(title)}
        expanded={expanded}
        panelId={panelId}
        onToggle={() => setExpanded(!expanded)}
        label={label}
      />
      <div id={panelId} className="lwy-nav-section-items" hidden={!expanded}>
        {items.map((item) => (
          <NavigationItem
            key={item.id}
            item={item}
            activeId={activeId}
            onSelect={onSelect}
            label={label}
          />
        ))}
      </div>
    </div>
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
  activeId,
  onSelect,
  label,
}: {
  item: NavItem;
  activeId: string | null;
  onSelect: (item: NavItem) => void;
  label: (text: string) => string;
}) {
  const activeChild = hasActiveDescendant(item, activeId);
  const shouldOpen = item.id === activeId || activeChild;
  const [expanded, setExpanded] = useState(shouldOpen);
  const panelId = useId();
  useEffect(() => {
    setExpanded(shouldOpen);
  }, [shouldOpen]);
  const open = expanded;
  const active = item.id === activeId;
  return (
    <div className="lwy-nav-item-group">
      <div
        className={`lwy-nav-row ${active ? 'is-active' : ''} ${activeChild ? 'has-active-child' : ''}`}
      >
        <button
          type="button"
          aria-current={active ? 'page' : undefined}
          onClick={() => onSelect(item)}
        >
          <Icon name={item.icon ?? Icons.Feature} size={17} />
          <span>{label(item.menu)}</span>
          {item.proxied && <Icon name={Icons.External} size={12} />}
        </button>
        {item.children?.length ? (
          <button
            className="lwy-nav-expander"
            type="button"
            aria-label={label('Toggle') + ' ' + label(item.menu)}
            aria-expanded={open}
            aria-controls={panelId}
            onClick={() => setExpanded(!open)}
          >
            <Icon name={open ? Icons.ChevronDown : Icons.ChevronRight} size={13} />
          </button>
        ) : null}
      </div>
      {item.children?.length ? (
        <div id={panelId} className="lwy-nav-children" hidden={!open}>
          {item.children.map((child) => (
            <NavigationItem
              key={child.id}
              item={child}
              activeId={activeId}
              onSelect={onSelect}
              label={label}
            />
          ))}
        </div>
      ) : null}
    </div>
  );
}

function containsActiveItem(item: NavItem, activeId: string | null): boolean {
  return item.id === activeId || hasActiveDescendant(item, activeId);
}

function hasActiveDescendant(item: NavItem, activeId: string | null): boolean {
  return (
    !!activeId &&
    !!item.children?.some((child) => child.id === activeId || hasActiveDescendant(child, activeId))
  );
}
