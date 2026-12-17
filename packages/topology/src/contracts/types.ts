import type { ReactNode } from 'react';

/** Structural tier of a node in a radial topology graph. */
export type TopologyNodeKind = 'root' | 'pillar' | 'cluster' | 'leaf';

/** Visual emphasis tone for metadata badges inside topology nodes and popovers. */
export type TopologyBadgeTone = 'neutral' | 'accent' | 'good' | 'warn' | 'bad';

/** Pill badge attached to a node's detail popover. */
export interface TopologyBadge {
  readonly label: string;
  readonly tone?: TopologyBadgeTone;
}

/** Key-value detail entry shown in the floating detail card. */
export interface TopologyMetaItem {
  readonly label: string;
  readonly value: string;
  readonly mono?: boolean;
}

/** One-click action surfaced on a node's detail card. */
export type TopologyAction =
  | { readonly kind: 'external'; readonly label: string; readonly href: string }
  | { readonly kind: 'copy'; readonly label: string; readonly value: string }
  | { readonly kind: 'internal'; readonly label: string; readonly href: string };

/** Domain-agnostic node payload consumed by {@link TopologyMap}. */
export interface TopologyNodeData {
  readonly id: string;
  readonly parentId: string | null;
  readonly kind: TopologyNodeKind;
  readonly label: string;
  readonly subtitle?: string;
  readonly summary?: string;
  readonly count?: number;
  readonly pillarId?: string;
  readonly accentColor?: string;
  readonly kindLabel?: string;
  readonly badges?: readonly TopologyBadge[];
  readonly meta?: readonly TopologyMetaItem[];
  readonly actions?: readonly TopologyAction[];
  readonly relatedIds?: readonly string[];
  readonly searchText?: string;
}

/** Top-level pillar filter pill shown in the topology toolbar. */
export interface TopologyPillarFilter {
  readonly id: string;
  readonly label: string;
  readonly count: number;
  readonly color?: string;
}

/** Caller-supplied localized chrome labels (English defaults are provided). */
export interface TopologyLabels {
  readonly searchPlaceholder: string;
  readonly allPillars: string;
  readonly expandAll: string;
  readonly backboneOnly: string;
  readonly fitView: string;
  readonly centerRoot: string;
  readonly zoomIn: string;
  readonly zoomOut: string;
  readonly toggleMiniMap: string;
  readonly previousMatch: string;
  readonly nextMatch: string;
  readonly clearSearch: string;
  readonly closeDetail: string;
  readonly copied: string;
  readonly relatedHeading: string;
  readonly expandBranch: string;
  readonly collapseBranch: string;
  readonly emptySearch: string;
  readonly matchCounter: (current: number, total: number) => string;
  readonly nodeCountSummary: (visible: number, total: number) => string;
}

/** Default English labels used when a consumer omits {@link TopologyMapProps.labels}. */
export const DEFAULT_TOPOLOGY_LABELS: TopologyLabels = {
  searchPlaceholder: 'Search nodes, repositories, services, docs...',
  allPillars: 'All',
  expandAll: 'Expand all',
  backboneOnly: 'Backbone',
  fitView: 'Fit',
  centerRoot: 'Center',
  zoomIn: 'Zoom in',
  zoomOut: 'Zoom out',
  toggleMiniMap: 'MiniMap',
  previousMatch: 'Previous match',
  nextMatch: 'Next match',
  clearSearch: 'Clear search',
  closeDetail: 'Close details',
  copied: 'Copied',
  relatedHeading: 'Related nodes',
  expandBranch: 'Expand branch',
  collapseBranch: 'Collapse branch',
  emptySearch: 'No matching nodes',
  matchCounter: (current, total) => `${current} / ${total}`,
  nodeCountSummary: (visible, total) => `${visible} / ${total}`,
};

/** Props for the {@link TopologyMap} interactive radial topology component. */
export interface TopologyMapProps {
  readonly nodes: readonly TopologyNodeData[];
  readonly pillars?: readonly TopologyPillarFilter[];
  readonly activePillar?: string;
  readonly onPillarChange?: (pillarId: string) => void;
  readonly query?: string;
  readonly onQueryChange?: (query: string) => void;
  readonly onNavigate?: (href: string) => void;
  readonly labels?: Partial<TopologyLabels>;
  readonly toolbarTrailing?: ReactNode;
  readonly minHeight?: number;
  readonly className?: string;
}
