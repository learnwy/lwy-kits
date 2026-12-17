import type { TopologyNodeData } from '#topology/contracts';
import { nodeSize, type PositionedNode } from './metrics';

interface MutableNode {
  readonly data: TopologyNodeData;
  cx: number;
  cy: number;
  readonly width: number;
  readonly height: number;
  angle: number;
  radius: number;
}

const PILLAR_RADIUS = 270;
const CLUSTER_BASE_RADIUS = 520;
const LEAF_BASE_RADIUS = 770;
const LEAF_RING_STEP = 110;
const OVERLAP_GAP = 14;
const MAX_RELAX_PASSES = 64;

function makeMutable(data: TopologyNodeData, angle: number, radius: number): MutableNode {
  const { width, height } = nodeSize(data);
  return {
    data,
    cx: Math.cos(angle) * radius,
    cy: Math.sin(angle) * radius,
    width,
    height,
    angle,
    radius,
  };
}

function groupByParent(nodes: readonly TopologyNodeData[]): Map<string, TopologyNodeData[]> {
  const map = new Map<string, TopologyNodeData[]>();
  for (const node of nodes) {
    if (!node.parentId) continue;
    const list = map.get(node.parentId);
    if (list) list.push(node);
    else map.set(node.parentId, [node]);
  }
  return map;
}

function placeLeaves(
  leaves: readonly TopologyNodeData[],
  clusterAngle: number,
  sectorSpan: number,
  out: MutableNode[],
): void {
  if (leaves.length === 0) return;
  let index = 0;
  let ring = 0;
  while (index < leaves.length) {
    const radius = LEAF_BASE_RADIUS + ring * LEAF_RING_STEP;
    const arcLength = Math.max(240, sectorSpan * radius);
    const capacity = Math.max(1, Math.floor(arcLength / 205));
    const slice = leaves.slice(index, index + capacity);
    const count = slice.length;
    const step = count === 1 ? 0 : Math.min(sectorSpan / count, 235 / radius);
    const startAngle = clusterAngle - ((count - 1) * step) / 2;
    for (let i = 0; i < count; i += 1) {
      const leaf = slice[i];
      if (!leaf) continue;
      out.push(makeMutable(leaf, startAngle + i * step, radius));
    }
    index += count;
    ring += 1;
  }
}

function overlapAmount(
  a: MutableNode,
  b: MutableNode,
  gap: number,
): { dx: number; dy: number } | null {
  const ox = (a.width + b.width) / 2 + gap - Math.abs(a.cx - b.cx);
  const oy = (a.height + b.height) / 2 + gap - Math.abs(a.cy - b.cy);
  if (ox <= 0 || oy <= 0) return null;
  return { dx: ox, dy: oy };
}

function resolveCollisions(nodes: MutableNode[]): void {
  for (let pass = 0; pass < MAX_RELAX_PASSES; pass += 1) {
    let moved = false;
    for (let i = 0; i < nodes.length; i += 1) {
      const a = nodes[i];
      if (!a) continue;
      for (let j = i + 1; j < nodes.length; j += 1) {
        const b = nodes[j];
        if (!b) continue;
        const hit = overlapAmount(a, b, OVERLAP_GAP);
        if (!hit) continue;
        moved = true;
        const aFixed = a.data.kind === 'root';
        const bFixed = b.data.kind === 'root';
        if (hit.dx < hit.dy) {
          const sign = a.cx === b.cx ? (i < j ? -1 : 1) : Math.sign(b.cx - a.cx);
          const shift = hit.dx + 1;
          if (aFixed) b.cx += sign * shift;
          else if (bFixed) a.cx -= sign * shift;
          else {
            a.cx -= sign * (shift * 0.5);
            b.cx += sign * (shift * 0.5);
          }
        } else {
          const sign = a.cy === b.cy ? (i < j ? -1 : 1) : Math.sign(b.cy - a.cy);
          const shift = hit.dy + 1;
          if (aFixed) b.cy += sign * shift;
          else if (bFixed) a.cy -= sign * shift;
          else {
            a.cy -= sign * (shift * 0.5);
            b.cy += sign * (shift * 0.5);
          }
        }
      }
    }
    if (!moved) break;
  }
}

/** Computes a deterministic, collision-free radial layout for the visible node slice. */
export function computeRadialLayout(visibleNodes: readonly TopologyNodeData[]): PositionedNode[] {
  const root = visibleNodes.find((node) => node.kind === 'root');
  if (!root) return [];

  const childrenByParent = groupByParent(visibleNodes);
  const placed: MutableNode[] = [makeMutable(root, 0, 0)];
  const pillars = childrenByParent.get(root.id) ?? [];
  const pillarCount = Math.max(1, pillars.length);
  const sector = (Math.PI * 2) / pillarCount;

  for (let pIndex = 0; pIndex < pillars.length; pIndex += 1) {
    const pillar = pillars[pIndex];
    if (!pillar) continue;
    const pillarAngle = -Math.PI / 2 + pIndex * sector;
    placed.push(makeMutable(pillar, pillarAngle, PILLAR_RADIUS));

    const clusters = childrenByParent.get(pillar.id) ?? [];
    const clusterCount = clusters.length;
    if (clusterCount === 0) continue;

    const clusterSpan = Math.min(sector * 0.88, Math.max(0.45, clusterCount * 0.34));
    const clusterRadius = CLUSTER_BASE_RADIUS + Math.max(0, clusterCount - 4) * 32;
    const clusterStep = clusterCount === 1 ? 0 : clusterSpan / (clusterCount - 1);
    const firstClusterAngle = pillarAngle - clusterSpan / 2;

    for (let cIndex = 0; cIndex < clusterCount; cIndex += 1) {
      const cluster = clusters[cIndex];
      if (!cluster) continue;
      const clusterAngle =
        clusterCount === 1 ? pillarAngle : firstClusterAngle + cIndex * clusterStep;
      placed.push(makeMutable(cluster, clusterAngle, clusterRadius));

      const leaves = childrenByParent.get(cluster.id) ?? [];
      const leafSpan = Math.max(
        0.32,
        Math.min(sector * 0.82, sector / Math.max(1, clusterCount * 0.72)),
      );
      placeLeaves(leaves, clusterAngle, leafSpan, placed);
    }
  }

  resolveCollisions(placed);

  return placed.map((node) => {
    const cx = Math.round(node.cx);
    const cy = Math.round(node.cy);
    return {
      data: node.data,
      cx,
      cy,
      x: Math.round(cx - node.width / 2),
      y: Math.round(cy - node.height / 2),
      width: node.width,
      height: node.height,
      angle: Math.atan2(cy, cx),
      radius: Math.hypot(cx, cy),
    };
  });
}

/** Verifies no two positioned nodes overlap (strictly positive separation on at least one axis). */
export function findOverlaps(
  nodes: readonly PositionedNode[],
  minGap = 0,
): Array<[string, string]> {
  const overlaps: Array<[string, string]> = [];
  for (let i = 0; i < nodes.length; i += 1) {
    const a = nodes[i];
    if (!a) continue;
    for (let j = i + 1; j < nodes.length; j += 1) {
      const b = nodes[j];
      if (!b) continue;
      const ox = (a.width + b.width) / 2 + minGap - Math.abs(a.cx - b.cx);
      const oy = (a.height + b.height) / 2 + minGap - Math.abs(a.cy - b.cy);
      if (ox > 0 && oy > 0) overlaps.push([a.data.id, b.data.id]);
    }
  }
  return overlaps;
}
