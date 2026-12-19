import type { TopologyNodeData, TopologyNodeKind } from '#topology/contracts';

/** Geometric size and world coordinates of a laid-out topology node. */
export interface PositionedNode {
  readonly data: TopologyNodeData;
  /** Center X in world coordinates. */
  readonly cx: number;
  /** Center Y in world coordinates. */
  readonly cy: number;
  /** Top-left X (for React Flow positioning). */
  readonly x: number;
  /** Top-left Y (for React Flow positioning). */
  readonly y: number;
  readonly width: number;
  readonly height: number;
  readonly angle: number;
  readonly radius: number;
}

/** Axis-aligned world bounding box. */
export interface WorldBounds {
  readonly minX: number;
  readonly maxX: number;
  readonly minY: number;
  readonly maxY: number;
  readonly width: number;
  readonly height: number;
}

/** Counts visual character units (CJK characters count as ~1.8 Latin units). */
export function textUnits(text: string): number {
  let units = 0;
  for (const ch of text) {
    const code = ch.codePointAt(0) ?? 0;
    units += code > 0x2e80 ? 1.85 : 1;
  }
  return units;
}

/** Computes legible pill dimensions for each tier of the radial hierarchy. */
export function nodeSize(node: Pick<TopologyNodeData, 'kind' | 'label'>): {
  width: number;
  height: number;
} {
  const units = textUnits(node.label);
  switch (node.kind) {
    case 'root':
      return { width: 214, height: 82 };
    case 'pillar':
      return { width: Math.min(236, Math.max(182, Math.ceil(units * 7.4 + 68))), height: 58 };
    case 'cluster':
      return { width: Math.min(232, Math.max(162, Math.ceil(units * 7.2 + 66))), height: 42 };
    case 'leaf':
      return { width: Math.min(276, Math.max(140, Math.ceil(units * 7.0 + 54))), height: 34 };
  }
}

/** Clips label text cleanly to fit inside its pill width without overflowing. */
export function clipLabel(label: string, width: number, kind: TopologyNodeKind): string {
  const pad = kind === 'root' ? 40 : kind === 'pillar' ? 62 : 52;
  const maxUnits = Math.max(8, Math.floor((width - pad) / 7.1));
  if (textUnits(label) <= maxUnits) return label;
  let acc = 0;
  let out = '';
  for (const ch of label) {
    const step = (ch.codePointAt(0) ?? 0) > 0x2e80 ? 1.85 : 1;
    if (acc + step > maxUnits - 1.5) break;
    out += ch;
    acc += step;
  }
  return `${out.trimEnd()}…`;
}

/** Computes the combined world bounding box for a non-empty list of positioned nodes. */
export function computeBoundingBox(nodes: readonly PositionedNode[], pad = 0): WorldBounds {
  if (nodes.length === 0) {
    return { minX: -120, maxX: 120, minY: -80, maxY: 80, width: 240, height: 160 };
  }
  let minX = Number.POSITIVE_INFINITY;
  let maxX = Number.NEGATIVE_INFINITY;
  let minY = Number.POSITIVE_INFINITY;
  let maxY = Number.NEGATIVE_INFINITY;
  for (const node of nodes) {
    minX = Math.min(minX, node.x - pad);
    maxX = Math.max(maxX, node.x + node.width + pad);
    minY = Math.min(minY, node.y - pad);
    maxY = Math.max(maxY, node.y + node.height + pad);
  }
  return {
    minX,
    maxX,
    minY,
    maxY,
    width: Math.max(1, maxX - minX),
    height: Math.max(1, maxY - minY),
  };
}
