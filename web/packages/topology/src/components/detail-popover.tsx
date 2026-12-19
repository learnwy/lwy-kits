import { Button } from '@learnwy/ui';
import { useEffect, useState } from 'react';
import type { TopologyAction, TopologyLabels, TopologyNodeData } from '#topology/contracts';
import { copyToClipboard } from '#topology/state';

export interface DetailPopoverProps {
  readonly node: TopologyNodeData;
  readonly relatedNodes: readonly TopologyNodeData[];
  readonly labels: TopologyLabels;
  readonly expandable: boolean;
  readonly expanded: boolean;
  readonly onToggleExpand: () => void;
  readonly onSelectRelated: (nodeId: string) => void;
  readonly onNavigate?: (href: string) => void;
  readonly onClose: () => void;
}

/** Lightweight floating detail card anchored inside the topology canvas. */
export function DetailPopover({
  node,
  relatedNodes,
  labels,
  expandable,
  expanded,
  onToggleExpand,
  onSelectRelated,
  onNavigate,
  onClose,
}: DetailPopoverProps) {
  const [copiedEntry, setCopiedEntry] = useState<{ nodeId: string; value: string } | null>(null);

  useEffect(() => {
    if (!copiedEntry) return;
    const timer = window.setTimeout(() => setCopiedEntry(null), 1600);
    return () => window.clearTimeout(timer);
  }, [copiedEntry]);

  const handleCopy = async (action: Extract<TopologyAction, { kind: 'copy' }>) => {
    const ok = await copyToClipboard(action.value);
    if (ok) setCopiedEntry({ nodeId: node.id, value: action.value });
  };

  const handleInternal = (href: string) => {
    if (onNavigate) onNavigate(href);
    else if (typeof window !== 'undefined') window.location.hash = href;
  };

  return (
    <aside className="lwy-topology-popover" aria-label={node.label}>
      <div className="lwy-topology-popover-head">
        <div className="lwy-topology-popover-badges">
          {node.kindLabel ? (
            <span className="lwy-topology-badge" data-tone="accent">
              {node.kindLabel}
            </span>
          ) : null}
          {node.badges?.map((badge) => (
            <span
              key={`${badge.label}-${badge.tone ?? 'neutral'}`}
              className="lwy-topology-badge"
              data-tone={badge.tone ?? 'neutral'}
            >
              {badge.label}
            </span>
          ))}
        </div>
        <Button size="sm" variant="ghost" aria-label={labels.closeDetail} onClick={onClose}>
          ×
        </Button>
      </div>

      <h3 className="lwy-topology-popover-title">{node.label}</h3>
      {node.subtitle ? <p className="lwy-topology-popover-sub">{node.subtitle}</p> : null}
      {node.summary ? <p className="lwy-topology-popover-summary">{node.summary}</p> : null}

      {node.meta && node.meta.length > 0 ? (
        <dl className="lwy-topology-popover-meta">
          {node.meta.map((item) => (
            <div key={`${item.label}:${item.value}`} className="lwy-topology-popover-meta-row">
              <dt>{item.label}</dt>
              <dd data-mono={item.mono ? 'true' : undefined}>{item.value}</dd>
            </div>
          ))}
        </dl>
      ) : null}

      <div className="lwy-topology-popover-actions">
        {expandable ? (
          <Button size="sm" variant="secondary" onClick={onToggleExpand}>
            {expanded ? labels.collapseBranch : labels.expandBranch}
          </Button>
        ) : null}
        {node.actions?.map((action) => {
          if (action.kind === 'external') {
            return (
              <a
                key={`ext:${action.href}`}
                className="lwy-topology-action-link"
                href={action.href}
                target="_blank"
                rel="noopener noreferrer"
              >
                <span>{action.label}</span>
                <span aria-hidden="true">↗</span>
              </a>
            );
          }
          if (action.kind === 'copy') {
            const isCopied = copiedEntry?.nodeId === node.id && copiedEntry.value === action.value;
            return (
              <Button
                key={`copy:${action.value}`}
                size="sm"
                variant="secondary"
                onClick={() => void handleCopy(action)}
              >
                {isCopied ? `${labels.copied} ✓` : action.label}
              </Button>
            );
          }
          return (
            <Button
              key={`in:${action.href}`}
              size="sm"
              variant="primary"
              onClick={() => handleInternal(action.href)}
            >
              {action.label} →
            </Button>
          );
        })}
      </div>

      {relatedNodes.length > 0 ? (
        <div className="lwy-topology-popover-related">
          <div className="lwy-topology-popover-related-title">{labels.relatedHeading}</div>
          <div className="lwy-topology-popover-related-list">
            {relatedNodes.map((rel) => (
              <button
                key={rel.id}
                type="button"
                className="lwy-topology-related-chip"
                onClick={() => onSelectRelated(rel.id)}
              >
                {rel.label}
              </button>
            ))}
          </div>
        </div>
      ) : null}
    </aside>
  );
}
