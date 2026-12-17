import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
  computeRadialLayout,
  emptyExpansion,
  expandAllNodes,
  findOverlaps,
  toggleNodeExpansion,
  visibleNodesForState,
} from '@learnwy/topology/core';

function sampleGraph(pillarCount = 6, clustersPerPillar = 3, leavesPerCluster = 6) {
  const nodes = [
    { id: 'root', parentId: null, kind: 'root', label: 'Platform Topology', count: 0 },
  ];
  for (let p = 0; p < pillarCount; p += 1) {
    const pillarId = `pillar-${p}`;
    nodes.push({
      id: pillarId,
      parentId: 'root',
      kind: 'pillar',
      label: `Pillar ${p + 1}`,
      pillarId,
      count: clustersPerPillar * leavesPerCluster,
    });
    for (let c = 0; c < clustersPerPillar; c += 1) {
      const clusterId = `${pillarId}-cluster-${c}`;
      nodes.push({
        id: clusterId,
        parentId: pillarId,
        kind: 'cluster',
        label: `Cluster ${p + 1}.${c + 1}`,
        pillarId,
        count: leavesPerCluster,
      });
      for (let l = 0; l < leavesPerCluster; l += 1) {
        nodes.push({
          id: `${clusterId}-leaf-${l}`,
          parentId: clusterId,
          kind: 'leaf',
          label: `service-module-${p + 1}-${c + 1}-${l + 1}`,
          pillarId,
        });
      }
    }
  }
  return nodes;
}

describe('@learnwy/topology radial layout & expansion', () => {
  it('initial expansion reveals only root and pillars for immediate readability', () => {
    const nodes = sampleGraph();
    const visible = visibleNodesForState(nodes, emptyExpansion());
    assert.ok(visible.some((n) => n.kind === 'root'));
    assert.ok(visible.some((n) => n.kind === 'pillar'));
    assert.equal(
      visible.some((n) => n.kind === 'cluster' || n.kind === 'leaf'),
      false,
    );
  });

  it('toggling pillar and cluster reveals only that branch without leaking siblings', () => {
    const nodes = sampleGraph();
    const afterPillar = toggleNodeExpansion(emptyExpansion(), { id: 'pillar-0', kind: 'pillar' });
    const visibleClusters = visibleNodesForState(nodes, afterPillar);
    assert.ok(visibleClusters.some((n) => n.id === 'pillar-0-cluster-0'));
    assert.equal(
      visibleClusters.some((n) => n.id === 'pillar-1-cluster-0'),
      false,
    );
    const afterCluster = toggleNodeExpansion(afterPillar, {
      id: 'pillar-0-cluster-0',
      kind: 'cluster',
    });
    const visibleLeaves = visibleNodesForState(nodes, afterCluster);
    assert.ok(visibleLeaves.some((n) => n.id === 'pillar-0-cluster-0-leaf-0'));
    assert.equal(
      visibleLeaves.some((n) => n.id === 'pillar-0-cluster-1-leaf-0'),
      false,
    );
  });

  it('produces zero bounding-box overlaps even when a dense graph is fully expanded', () => {
    const nodes = sampleGraph(6, 3, 7);
    const visible = visibleNodesForState(nodes, expandAllNodes(nodes));
    const positioned = computeRadialLayout(visible);
    assert.equal(positioned.length, visible.length);
    const overlaps = findOverlaps(positioned, 0);
    assert.deepEqual(overlaps, []);
  });
});
