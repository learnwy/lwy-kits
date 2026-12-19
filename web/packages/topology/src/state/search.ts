import type { TopologyNodeData } from '#topology/contracts';

/** Search matching state computed across the full graph. */
export interface SearchHighlight {
  readonly active: boolean;
  readonly matchIds: readonly string[];
  readonly matchSet: ReadonlySet<string>;
  readonly pathIds: ReadonlySet<string>;
  readonly highlightedEdgeIds: ReadonlySet<string>;
}

/** Selection spotlight state when a node is selected and search is inactive. */
export interface SelectionSpotlight {
  readonly active: boolean;
  readonly focusedNodeIds: ReadonlySet<string>;
  readonly ancestorEdgeIds: ReadonlySet<string>;
}

/** Canonical React Flow edge ID between a parent and child node. */
export function edgeId(parentId: string, childId: string): string {
  return `${parentId}->${childId}`;
}

function matchesQuery(node: TopologyNodeData, tokens: readonly string[]): boolean {
  const haystack = [
    node.label,
    node.subtitle ?? '',
    node.summary ?? '',
    node.kindLabel ?? '',
    node.searchText ?? '',
    ...(node.meta?.map((item) => `${item.label} ${item.value}`) ?? []),
  ]
    .join(' ')
    .toLowerCase();
  return tokens.every((token) => haystack.includes(token));
}

/** Computes matched nodes, their ancestor chains, and highlighted edges for a search query. */
export function computeSearchMatches(
  nodes: readonly TopologyNodeData[],
  nodesById: ReadonlyMap<string, TopologyNodeData>,
  rawQuery: string,
  activePillar?: string,
): SearchHighlight {
  const trimmed = rawQuery.trim().toLowerCase();
  if (!trimmed) {
    return {
      active: false,
      matchIds: [],
      matchSet: new Set<string>(),
      pathIds: new Set<string>(),
      highlightedEdgeIds: new Set<string>(),
    };
  }
  const tokens = trimmed.split(/\s+/).filter(Boolean);
  const pillarFilter = activePillar && activePillar !== 'all' ? activePillar : null;

  const matchIds: string[] = [];
  const matchSet = new Set<string>();
  const pathIds = new Set<string>();
  const highlightedEdgeIds = new Set<string>();

  for (const node of nodes) {
    if (node.kind === 'root') continue;
    if (pillarFilter && node.pillarId !== pillarFilter && node.id !== pillarFilter) continue;
    if (!matchesQuery(node, tokens)) continue;
    matchIds.push(node.id);
    matchSet.add(node.id);
    pathIds.add(node.id);

    let cursor: TopologyNodeData | undefined = node;
    while (cursor?.parentId) {
      highlightedEdgeIds.add(edgeId(cursor.parentId, cursor.id));
      pathIds.add(cursor.parentId);
      cursor = nodesById.get(cursor.parentId);
    }
  }

  return { active: true, matchIds, matchSet, pathIds, highlightedEdgeIds };
}

/**
 * Computes the soft spotlight around a selected node when search is inactive:
 * selected node + ancestor chain up to root + direct visible children + direct visible siblings.
 */
export function computeSelectionSpotlight(
  visibleNodes: readonly TopologyNodeData[],
  nodesById: ReadonlyMap<string, TopologyNodeData>,
  selectedId: string | null,
): SelectionSpotlight {
  if (!selectedId) {
    return {
      active: false,
      focusedNodeIds: new Set<string>(),
      ancestorEdgeIds: new Set<string>(),
    };
  }
  const selected = nodesById.get(selectedId);
  if (!selected) {
    return {
      active: false,
      focusedNodeIds: new Set<string>(),
      ancestorEdgeIds: new Set<string>(),
    };
  }

  const focusedNodeIds = new Set<string>([selected.id]);
  const ancestorEdgeIds = new Set<string>();

  let cursor: TopologyNodeData | undefined = selected;
  while (cursor?.parentId) {
    ancestorEdgeIds.add(edgeId(cursor.parentId, cursor.id));
    focusedNodeIds.add(cursor.parentId);
    cursor = nodesById.get(cursor.parentId);
  }

  for (const node of visibleNodes) {
    if (node.parentId === selected.id) {
      focusedNodeIds.add(node.id);
      ancestorEdgeIds.add(edgeId(selected.id, node.id));
    } else if (selected.parentId && node.parentId === selected.parentId) {
      focusedNodeIds.add(node.id);
    }
  }

  return { active: true, focusedNodeIds, ancestorEdgeIds };
}
