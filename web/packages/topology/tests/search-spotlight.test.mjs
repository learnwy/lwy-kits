import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
  computeRadialLayout,
  computeSearchMatches,
  computeSelectionSpotlight,
  edgeId,
  emptyExpansion,
  ensureAncestorsExpanded,
  expandAllNodes,
  toReactFlowGraph,
  visibleNodesForState,
} from '@learnwy/topology/core';

const NODES = [
  { id: 'root', parentId: null, kind: 'root', label: 'System Map' },
  {
    id: 'p1',
    parentId: 'root',
    kind: 'pillar',
    label: 'Observability',
    pillarId: 'p1',
    accentColor: '#2563eb',
  },
  {
    id: 'p2',
    parentId: 'root',
    kind: 'pillar',
    label: 'Delivery',
    pillarId: 'p2',
    accentColor: '#059669',
  },
  { id: 'c1', parentId: 'p1', kind: 'cluster', label: 'Dashboards', pillarId: 'p1' },
  {
    id: 'l1',
    parentId: 'c1',
    kind: 'leaf',
    label: 'Latency Overview',
    pillarId: 'p1',
    searchText: 'p99 telemetry',
  },
  { id: 'l2', parentId: 'c1', kind: 'leaf', label: 'Error Budget', pillarId: 'p1' },
];

describe('@learnwy/topology search, spotlight, and React Flow adapter', () => {
  it('auto-expands matching ancestry and dims unrelated branches in search mode', () => {
    const byId = new Map(NODES.map((n) => [n.id, n]));
    const search = computeSearchMatches(NODES, byId, 'telemetry');
    assert.equal(search.active, true);
    assert.ok(search.matchSet.has('l1'));
    assert.ok(search.pathIds.has('c1'));
    assert.ok(search.pathIds.has('p1'));
    assert.ok(search.pathIds.has('root'));
    assert.ok(search.highlightedEdgeIds.has(edgeId('c1', 'l1')));

    const visible = visibleNodesForState(NODES, emptyExpansion(), {
      forceVisibleIds: search.pathIds,
    });
    assert.ok(visible.some((n) => n.id === 'l1'));

    const positioned = computeRadialLayout(visible);
    const graph = toReactFlowGraph({
      positioned,
      expandedIds: new Set(['p1', 'c1']),
      expandableIds: new Set(['p1', 'p2', 'c1']),
      selectedId: null,
      activeMatchId: 'l1',
      search,
      spotlight: { active: false, focusedNodeIds: new Set(), ancestorEdgeIds: new Set() },
      defaultAccent: '#2563eb',
    });

    const hitNode = graph.nodes.find((n) => n.id === 'l1');
    const unrelatedPillar = graph.nodes.find((n) => n.id === 'p2');
    assert.equal(hitNode?.data.activeMatch, true);
    assert.equal(hitNode?.data.dimmed, false);
    assert.equal(unrelatedPillar?.data.dimmed, true);
  });

  it('spotlights selected node, ancestors, children, and siblings without mutating already-expanded state', () => {
    const byId = new Map(NODES.map((n) => [n.id, n]));
    const expanded = expandAllNodes(NODES);
    const sameRef = ensureAncestorsExpanded(expanded, byId, 'l1');
    assert.equal(sameRef, expanded);

    const visible = visibleNodesForState(NODES, expanded);
    const spotlight = computeSelectionSpotlight(visible, byId, 'l1');
    assert.equal(spotlight.active, true);
    assert.ok(spotlight.focusedNodeIds.has('l1'));
    assert.ok(spotlight.focusedNodeIds.has('l2'));
    assert.ok(spotlight.focusedNodeIds.has('c1'));
    assert.ok(spotlight.focusedNodeIds.has('p1'));
    assert.ok(spotlight.focusedNodeIds.has('root'));
    assert.equal(spotlight.focusedNodeIds.has('p2'), false);
  });
});
