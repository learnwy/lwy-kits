import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
  computeRadialLayout,
  computeSafeInsets,
  expandAllNodes,
  focusNodeInSafeArea,
  focusSubtreeInSafeArea,
  visibleNodesForState,
} from '@learnwy/topology/core';

const SAMPLE = [
  { id: 'root', parentId: null, kind: 'root', label: 'Topology Root' },
  { id: 'p1', parentId: 'root', kind: 'pillar', label: 'Architecture', pillarId: 'p1' },
  { id: 'c1', parentId: 'p1', kind: 'cluster', label: 'Repositories', pillarId: 'p1' },
  { id: 'l1', parentId: 'c1', kind: 'leaf', label: 'core/service-gateway', pillarId: 'p1' },
  { id: 'l2', parentId: 'c1', kind: 'leaf', label: 'core/edge-router', pillarId: 'p1' },
];

describe('@learnwy/topology safe-area viewport focusing', () => {
  it('zooms in to at least 1.08 when zoomed out and preserves higher user zoom', () => {
    const positioned = computeRadialLayout(visibleNodesForState(SAMPLE, expandAllNodes(SAMPLE)));
    const leaf = positioned.find((n) => n.data.id === 'l1');
    assert.ok(leaf);
    const size = { width: 1200, height: 760 };
    const insets = computeSafeInsets(size, true);

    const zoomedIn = focusNodeInSafeArea({ x: 600, y: 380, zoom: 0.6 }, leaf, size, insets);
    assert.ok(zoomedIn.zoom >= 1.08);

    const preserved = focusNodeInSafeArea({ x: 600, y: 380, zoom: 1.45 }, leaf, size, insets);
    assert.equal(preserved.zoom, 1.45);
  });

  it('shifts a node left out from under an open desktop detail popover', () => {
    const positioned = computeRadialLayout(visibleNodesForState(SAMPLE, expandAllNodes(SAMPLE)));
    const leaf = positioned.find((n) => n.data.id === 'l1');
    assert.ok(leaf);
    const size = { width: 1200, height: 760 };
    const insets = computeSafeInsets(size, true);

    // Place the node deliberately underneath the right-side popover (x > 950).
    const hiddenView = {
      x: Math.round(1050 - leaf.cx * 1.15),
      y: Math.round(350 - leaf.cy * 1.15),
      zoom: 1.15,
    };
    const next = focusNodeInSafeArea(hiddenView, leaf, size, insets);
    const rightEdge = (leaf.x + leaf.width) * next.zoom + next.x;
    assert.ok(rightEdge <= size.width - insets.right);
  });

  it('respects mobile bottom-sheet insets and centers expanded subtrees readably', () => {
    const positioned = computeRadialLayout(visibleNodesForState(SAMPLE, expandAllNodes(SAMPLE)));
    const size = { width: 420, height: 700 };
    const insets = computeSafeInsets(size, true);
    assert.ok(insets.bottom > 200);

    const subtree = positioned.filter((n) => n.data.id === 'c1' || n.data.parentId === 'c1');
    const focused = focusSubtreeInSafeArea(subtree, size, insets);
    assert.ok(focused.zoom >= 0.78 && focused.zoom <= 1.12);
  });
});
