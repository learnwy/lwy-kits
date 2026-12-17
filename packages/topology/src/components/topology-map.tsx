import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  TopologyCanvas,
  toReactFlowGraph,
  type ViewportCommand,
  type ViewportCommandPayload,
} from '#topology/canvas';
import {
  DEFAULT_TOPOLOGY_LABELS,
  type TopologyLabels,
  type TopologyMapProps,
  type TopologyNodeData,
} from '#topology/contracts';
import { computeRadialLayout, type PositionedNode } from '#topology/layout';
import {
  computeSearchMatches,
  computeSelectionSpotlight,
  emptyExpansion,
  ensureAncestorsExpanded,
  expandAllNodes,
  toggleNodeExpansion,
  visibleNodesForState,
  type ExpansionState,
} from '#topology/state';
import { DetailPopover } from './detail-popover';
import { TopologyToolbar } from './topology-toolbar';

const DEFAULT_ACCENT = 'var(--accent, #2563eb)';

/** Complete interactive radial network topology map built on @xyflow/react. */
export function TopologyMap({
  nodes,
  pillars = [],
  activePillar: controlledPillar,
  onPillarChange,
  query: controlledQuery,
  onQueryChange,
  onNavigate,
  labels: labelOverrides,
  toolbarTrailing,
  minHeight = 640,
  className,
}: TopologyMapProps) {
  const labels: TopologyLabels = useMemo(
    () => ({ ...DEFAULT_TOPOLOGY_LABELS, ...labelOverrides }),
    [labelOverrides],
  );

  const [internalPillar, setInternalPillar] = useState('all');
  const [internalQuery, setInternalQuery] = useState('');
  const activePillar = controlledPillar ?? internalPillar;
  const query = controlledQuery ?? internalQuery;

  const setActivePillar = useCallback(
    (next: string) => {
      if (onPillarChange) onPillarChange(next);
      else setInternalPillar(next);
    },
    [onPillarChange],
  );

  const setQuery = useCallback(
    (next: string) => {
      if (onQueryChange) onQueryChange(next);
      else setInternalQuery(next);
    },
    [onQueryChange],
  );

  const [expansion, setExpansion] = useState<ExpansionState>(() => emptyExpansion());
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [matchCursor, setMatchCursor] = useState(0);
  const [showMiniMap, setShowMiniMap] = useState(true);
  const [zoomPercent, setZoomPercent] = useState(100);
  const seqRef = useRef(1);
  const [command, setCommand] = useState<ViewportCommand>({ seq: 1, kind: 'fit' });

  const issueCommand = useCallback((next: ViewportCommandPayload) => {
    seqRef.current += 1;
    setCommand({ ...next, seq: seqRef.current });
  }, []);

  const nodesById = useMemo(() => {
    const map = new Map<string, TopologyNodeData>();
    for (const node of nodes) map.set(node.id, node);
    return map;
  }, [nodes]);

  const expandableIds = useMemo(() => {
    const parents = new Set<string>();
    for (const node of nodes) {
      if (node.parentId && (node.kind === 'cluster' || node.kind === 'leaf')) {
        parents.add(node.parentId);
      }
    }
    return parents;
  }, [nodes]);

  const search = useMemo(
    () => computeSearchMatches(nodes, nodesById, query, activePillar),
    [activePillar, nodes, nodesById, query],
  );

  const activeMatchIndex = search.matchIds.length > 0 ? matchCursor % search.matchIds.length : 0;
  const activeMatchId = search.active ? (search.matchIds[activeMatchIndex] ?? null) : null;

  const visibleNodes = useMemo(
    () =>
      visibleNodesForState(nodes, expansion, {
        activePillar,
        forceVisibleIds: search.active ? search.pathIds : undefined,
      }),
    [activePillar, expansion, nodes, search.active, search.pathIds],
  );

  const positioned = useMemo(() => computeRadialLayout(visibleNodes), [visibleNodes]);

  const positionedById = useMemo(() => {
    const map = new Map<string, PositionedNode>();
    for (const item of positioned) map.set(item.data.id, item);
    return map;
  }, [positioned]);

  const expandedIds = useMemo(() => {
    const merged = new Set<string>(expansion.pillars);
    for (const id of expansion.clusters) merged.add(id);
    if (activePillar !== 'all') merged.add(activePillar);
    return merged;
  }, [activePillar, expansion]);

  const spotlight = useMemo(
    () =>
      search.active
        ? { active: false, focusedNodeIds: new Set<string>(), ancestorEdgeIds: new Set<string>() }
        : computeSelectionSpotlight(visibleNodes, nodesById, selectedId),
    [nodesById, search.active, selectedId, visibleNodes],
  );

  const { nodes: flowNodes, edges: flowEdges } = useMemo(
    () =>
      toReactFlowGraph({
        positioned,
        expandedIds,
        expandableIds,
        selectedId,
        activeMatchId,
        search,
        spotlight,
        defaultAccent: DEFAULT_ACCENT,
      }),
    [activeMatchId, expandableIds, expandedIds, positioned, search, selectedId, spotlight],
  );

  useEffect(() => {
    setMatchCursor(0);
    if (search.active && search.matchIds[0]) {
      issueCommand({
        kind: 'focus-node',
        nodeId: search.matchIds[0],
        hasPopover: Boolean(selectedId),
      });
    }
  }, [issueCommand, search.active, search.matchIds, selectedId]);

  useEffect(() => {
    const onKeyDown = (event: globalThis.KeyboardEvent) => {
      if (event.key === 'Escape' && selectedId) {
        setSelectedId(null);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [selectedId]);

  const isFullyExpanded = useMemo(() => {
    let totalBranches = 0;
    for (const id of expandableIds) {
      const node = nodesById.get(id);
      if (node && (node.kind === 'pillar' || node.kind === 'cluster')) totalBranches += 1;
    }
    return totalBranches > 0 && expandedIds.size >= totalBranches;
  }, [expandableIds, expandedIds.size, nodesById]);

  const handleToggleExpandAll = useCallback(() => {
    setExpansion(isFullyExpanded ? emptyExpansion() : expandAllNodes(nodes));
    issueCommand({ kind: 'fit' });
  }, [isFullyExpanded, issueCommand, nodes]);

  const handlePillarChange = useCallback(
    (pillarId: string) => {
      setActivePillar(pillarId);
      setSelectedId(null);
      issueCommand({ kind: 'fit' });
    },
    [issueCommand, setActivePillar],
  );

  const handleNodeSelect = useCallback(
    (nodeId: string) => {
      const node = nodesById.get(nodeId);
      if (!node) return;
      if ((node.kind === 'pillar' || node.kind === 'cluster') && expandableIds.has(node.id)) {
        const wasExpanded = expandedIds.has(node.id);
        const nextExpansion = toggleNodeExpansion(expansion, node);
        setExpansion(nextExpansion);
        setSelectedId(node.id);
        if (!wasExpanded) {
          const childIds = nodes.filter((item) => item.parentId === node.id).map((item) => item.id);
          issueCommand({
            kind: 'focus-subtree',
            nodeIds: [node.id, ...childIds],
            hasPopover: true,
          });
          return;
        }
      } else {
        setExpansion((prev) => ensureAncestorsExpanded(prev, nodesById, node.id));
        setSelectedId(node.id);
      }
      issueCommand({ kind: 'focus-node', nodeId: node.id, hasPopover: true });
    },
    [expandableIds, expandedIds, expansion, issueCommand, nodes, nodesById],
  );

  const handleStepMatch = useCallback(
    (delta: number) => {
      const count = search.matchIds.length;
      if (count === 0) return;
      const nextIndex = (activeMatchIndex + delta + count) % count;
      setMatchCursor(nextIndex);
      const targetId = search.matchIds[nextIndex];
      if (!targetId) return;
      setSelectedId(targetId);
      issueCommand({ kind: 'focus-node', nodeId: targetId, hasPopover: true });
    },
    [activeMatchIndex, issueCommand, search.matchIds],
  );

  const selectedNode = selectedId ? (nodesById.get(selectedId) ?? null) : null;

  const relatedNodes = useMemo(() => {
    if (!selectedNode) return [];
    const seen = new Set<string>([selectedNode.id]);
    const list: TopologyNodeData[] = [];
    for (const id of selectedNode.relatedIds ?? []) {
      if (seen.has(id)) continue;
      const found = nodesById.get(id);
      if (found) {
        seen.add(id);
        list.push(found);
      }
    }
    if (list.length < 4 && selectedNode.parentId) {
      for (const candidate of nodes) {
        if (list.length >= 4) break;
        if (candidate.parentId === selectedNode.parentId && !seen.has(candidate.id)) {
          seen.add(candidate.id);
          list.push(candidate);
        }
      }
    }
    return list.slice(0, 4);
  }, [nodes, nodesById, selectedNode]);

  return (
    <section className={className ? `lwy-topology-shell ${className}` : 'lwy-topology-shell'}>
      <TopologyToolbar
        labels={labels}
        query={query}
        onQueryChange={setQuery}
        matchIndex={activeMatchIndex}
        matchTotal={search.matchIds.length}
        onPrevMatch={() => handleStepMatch(-1)}
        onNextMatch={() => handleStepMatch(1)}
        pillars={pillars}
        activePillar={activePillar}
        onPillarChange={handlePillarChange}
        isFullyExpanded={isFullyExpanded}
        onToggleExpandAll={handleToggleExpandAll}
        showMiniMap={showMiniMap}
        onToggleMiniMap={() => setShowMiniMap((prev) => !prev)}
        zoomPercent={zoomPercent}
        onZoomOut={() => issueCommand({ kind: 'zoom-out' })}
        onZoomReset={() => issueCommand({ kind: 'zoom-reset' })}
        onZoomIn={() => issueCommand({ kind: 'zoom-in' })}
        onFitView={() => issueCommand({ kind: 'fit' })}
        onCenterRoot={() => issueCommand({ kind: 'center-root' })}
        visibleCount={visibleNodes.length}
        totalCount={nodes.length}
        trailing={toolbarTrailing}
      />
      <div className="lwy-topology-stage" style={{ minHeight: `${minHeight}px` }}>
        <TopologyCanvas
          flowNodes={flowNodes}
          flowEdges={flowEdges}
          positionedById={positionedById}
          positionedList={positioned}
          showMiniMap={showMiniMap}
          hasPopover={Boolean(selectedNode)}
          command={command}
          onNodeSelect={handleNodeSelect}
          onPaneClear={() => setSelectedId(null)}
          onZoomChange={(zoom) => setZoomPercent(Math.round(zoom * 100))}
        />
        {selectedNode ? (
          <DetailPopover
            node={selectedNode}
            relatedNodes={relatedNodes}
            labels={labels}
            expandable={expandableIds.has(selectedNode.id)}
            expanded={expandedIds.has(selectedNode.id)}
            onToggleExpand={() => handleNodeSelect(selectedNode.id)}
            onSelectRelated={handleNodeSelect}
            onNavigate={onNavigate}
            onClose={() => setSelectedId(null)}
          />
        ) : null}
      </div>
    </section>
  );
}
