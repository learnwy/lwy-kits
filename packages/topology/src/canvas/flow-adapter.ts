import type { Edge, Node } from '@xyflow/react';
import type { TopologyNodeData } from '#topology/contracts';
import { clipLabel, type PositionedNode } from '#topology/layout';
import { edgeId, type SearchHighlight, type SelectionSpotlight } from '#topology/state';

/** Custom React Flow node payload rendered by {@link TopologyFlowNode}. */
export interface TopologyFlowNodeData extends Record<string, unknown> {
  readonly node: TopologyNodeData;
  readonly displayLabel: string;
  readonly width: number;
  readonly height: number;
  readonly accentColor: string;
  readonly expandable: boolean;
  readonly expanded: boolean;
  readonly selected: boolean;
  readonly matched: boolean;
  readonly activeMatch: boolean;
  readonly dimmed: boolean;
  readonly actionIndicator: 'external' | 'copy' | 'internal' | 'none';
}

export type TopologyFlowNodeType = Node<TopologyFlowNodeData, 'topologyPill'>;

export interface FlowAdapterInput {
  readonly positioned: readonly PositionedNode[];
  readonly expandedIds: ReadonlySet<string>;
  readonly expandableIds: ReadonlySet<string>;
  readonly selectedId: string | null;
  readonly activeMatchId: string | null;
  readonly search: SearchHighlight;
  readonly spotlight: SelectionSpotlight;
  readonly defaultAccent: string;
}

function primaryActionIndicator(node: TopologyNodeData): 'external' | 'copy' | 'internal' | 'none' {
  const first = node.actions?.[0];
  return first ? first.kind : 'none';
}

/** Converts positioned radial nodes and interaction states into React Flow nodes and edges. */
export function toReactFlowGraph(input: FlowAdapterInput): {
  nodes: TopologyFlowNodeType[];
  edges: Edge[];
} {
  const accentById = new Map<string, string>();
  const visibleIds = new Set<string>();
  for (const item of input.positioned) {
    visibleIds.add(item.data.id);
    if (item.data.accentColor) accentById.set(item.data.id, item.data.accentColor);
  }

  const nodes: TopologyFlowNodeType[] = input.positioned.map((item) => {
    const { data } = item;
    const accent =
      data.accentColor ??
      (data.pillarId ? accentById.get(data.pillarId) : undefined) ??
      input.defaultAccent;
    const matched = input.search.matchSet.has(data.id);
    const activeMatch = input.activeMatchId === data.id;
    const selected = input.selectedId === data.id;

    let dimmed = false;
    if (input.search.active) {
      dimmed = !input.search.pathIds.has(data.id);
    } else if (input.spotlight.active) {
      dimmed = !input.spotlight.focusedNodeIds.has(data.id);
    }

    return {
      id: data.id,
      type: 'topologyPill',
      position: { x: item.x, y: item.y },
      draggable: false,
      selectable: true,
      width: item.width,
      height: item.height,
      style: { width: item.width, height: item.height },
      data: {
        node: data,
        displayLabel: clipLabel(data.label, item.width, data.kind),
        width: item.width,
        height: item.height,
        accentColor: accent,
        expandable: input.expandableIds.has(data.id),
        expanded: input.expandedIds.has(data.id),
        selected,
        matched,
        activeMatch,
        dimmed,
        actionIndicator: primaryActionIndicator(data),
      },
    };
  });

  const edges: Edge[] = [];
  for (const item of input.positioned) {
    const parentId = item.data.parentId;
    if (!parentId || !visibleIds.has(parentId)) continue;
    const id = edgeId(parentId, item.data.id);
    const accent =
      item.data.accentColor ??
      (item.data.pillarId ? accentById.get(item.data.pillarId) : undefined) ??
      input.defaultAccent;

    const highlighted = input.search.active
      ? input.search.highlightedEdgeIds.has(id)
      : input.spotlight.active && input.spotlight.ancestorEdgeIds.has(id);

    const dimmed = input.search.active ? !highlighted : input.spotlight.active && !highlighted;

    edges.push({
      id,
      source: parentId,
      target: item.data.id,
      type: 'straight',
      selectable: false,
      focusable: false,
      animated: highlighted && input.search.active,
      style: {
        stroke: highlighted ? accent : 'var(--border-strong, #94a3b8)',
        strokeWidth: highlighted ? 2.4 : item.data.kind === 'pillar' ? 1.8 : 1.35,
        opacity: dimmed ? 0.14 : highlighted ? 0.96 : 0.48,
      },
    });
  }

  return { nodes, edges };
}
