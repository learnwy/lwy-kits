import type { TopologyNodeData } from '#topology/contracts';

/** Set of expanded pillar and cluster node IDs (root is always expanded). */
export interface ExpansionState {
  readonly pillars: ReadonlySet<string>;
  readonly clusters: ReadonlySet<string>;
}

/** Initial state: Root + Pillars visible for immediate readability (clusters expand on demand). */
export function emptyExpansion(): ExpansionState {
  return { pillars: new Set<string>(), clusters: new Set<string>() };
}

/** Expands every pillar (revealing all clusters) while keeping leaves collapsed. */
export function backboneExpansion(nodes: readonly TopologyNodeData[]): ExpansionState {
  const pillars = new Set<string>();
  for (const node of nodes) {
    if (node.kind === 'pillar') pillars.add(node.id);
  }
  return { pillars, clusters: new Set<string>() };
}

/** Expands every pillar and every cluster (full graph view). */
export function expandAllNodes(nodes: readonly TopologyNodeData[]): ExpansionState {
  const pillars = new Set<string>();
  const clusters = new Set<string>();
  for (const node of nodes) {
    if (node.kind === 'pillar') pillars.add(node.id);
    else if (node.kind === 'cluster') clusters.add(node.id);
  }
  return { pillars, clusters };
}

/** Toggles a single pillar or cluster node without mutating unrelated branches. */
export function toggleNodeExpansion(
  state: ExpansionState,
  node: Pick<TopologyNodeData, 'id' | 'kind'>,
): ExpansionState {
  if (node.kind === 'pillar') {
    const pillars = new Set(state.pillars);
    if (pillars.has(node.id)) pillars.delete(node.id);
    else pillars.add(node.id);
    return { pillars, clusters: state.clusters };
  }
  if (node.kind === 'cluster') {
    const clusters = new Set(state.clusters);
    if (clusters.has(node.id)) clusters.delete(node.id);
    else clusters.add(node.id);
    return { pillars: state.pillars, clusters };
  }
  return state;
}

/** Ensures every ancestor pillar/cluster of `nodeId` is expanded; returns same reference if unchanged. */
export function ensureAncestorsExpanded(
  state: ExpansionState,
  nodesById: ReadonlyMap<string, TopologyNodeData>,
  nodeId: string,
): ExpansionState {
  let nextPillars: Set<string> | null = null;
  let nextClusters: Set<string> | null = null;
  let cursor = nodesById.get(nodeId)?.parentId ?? null;
  while (cursor) {
    const ancestor = nodesById.get(cursor);
    if (!ancestor) break;
    if (ancestor.kind === 'pillar' && !state.pillars.has(ancestor.id)) {
      nextPillars ??= new Set(state.pillars);
      nextPillars.add(ancestor.id);
    } else if (ancestor.kind === 'cluster' && !state.clusters.has(ancestor.id)) {
      nextClusters ??= new Set(state.clusters);
      nextClusters.add(ancestor.id);
    }
    cursor = ancestor.parentId;
  }
  if (!nextPillars && !nextClusters) return state;
  return {
    pillars: nextPillars ?? state.pillars,
    clusters: nextClusters ?? state.clusters,
  };
}

/** Filters the full node list down to the visible slice under the active pillar, expansion, and search overrides. */
export function visibleNodesForState(
  nodes: readonly TopologyNodeData[],
  expansion: ExpansionState,
  options: {
    readonly activePillar?: string;
    readonly forceVisibleIds?: ReadonlySet<string>;
  } = {},
): TopologyNodeData[] {
  const activePillar =
    options.activePillar && options.activePillar !== 'all' ? options.activePillar : null;
  const forced = options.forceVisibleIds;

  return nodes.filter((node) => {
    if (node.kind === 'root') return true;
    if (activePillar && node.pillarId !== activePillar && node.id !== activePillar) return false;
    if (forced?.has(node.id)) return true;
    if (node.kind === 'pillar') return true;
    if (node.kind === 'cluster') {
      return (
        Boolean(activePillar) || (node.parentId !== null && expansion.pillars.has(node.parentId))
      );
    }
    // Leaf node: visible when its cluster is expanded and its pillar is expanded (or focused).
    const pillarVisible =
      Boolean(activePillar) ||
      (node.pillarId !== undefined && expansion.pillars.has(node.pillarId));
    return pillarVisible && node.parentId !== null && expansion.clusters.has(node.parentId);
  });
}
