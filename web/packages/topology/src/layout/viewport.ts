import { computeBoundingBox, type PositionedNode } from './metrics';

/** React Flow compatible viewport state (`screen = world * zoom + offset`). */
export interface ViewportTransform {
  readonly x: number;
  readonly y: number;
  readonly zoom: number;
}

/** Canvas container dimensions in CSS pixels. */
export interface ViewportSize {
  readonly width: number;
  readonly height: number;
}

/** Reserved UI padding (toolbar / right popover / mobile bottom sheet) in CSS pixels. */
export interface SafeInsets {
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
  readonly left: number;
}

export const MIN_ZOOM = 0.25;
export const MAX_ZOOM = 2.2;

/** Clamps a zoom factor to readable bounds. */
export function clampZoom(zoom: number): number {
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, Number(zoom.toFixed(3))));
}

/** Computes safe canvas insets reserving space for an open detail popover or mobile sheet. */
export function computeSafeInsets(size: ViewportSize, hasPopover: boolean): SafeInsets {
  const isCompact = size.width < 760;
  if (!hasPopover) {
    return { top: 24, right: 24, bottom: 24, left: 24 };
  }
  if (isCompact) {
    const sheetHeight = Math.min(340, Math.round(size.height * 0.44));
    return { top: 20, right: 16, bottom: sheetHeight + 18, left: 16 };
  }
  return { top: 24, right: 384, bottom: 24, left: 24 };
}

function safeBox(size: ViewportSize, insets: SafeInsets) {
  const left = insets.left;
  const top = insets.top;
  const right = Math.max(left + 120, size.width - insets.right);
  const bottom = Math.max(top + 80, size.height - insets.bottom);
  return { left, top, right, bottom, width: right - left, height: bottom - top };
}

/** Fits all given positioned nodes cleanly inside the safe viewport rectangle. */
export function computeFitViewport(
  nodes: readonly PositionedNode[],
  size: ViewportSize,
  insets: SafeInsets,
  options: { readonly minZoom?: number; readonly maxZoom?: number; readonly pad?: number } = {},
): ViewportTransform {
  const bounds = computeBoundingBox(nodes, options.pad ?? 42);
  const safe = safeBox(size, insets);
  const rawZoom = Math.min(safe.width / bounds.width, safe.height / bounds.height);
  const upper = options.maxZoom ?? 1.1;
  const lower = options.minZoom ?? MIN_ZOOM;
  const zoom = clampZoom(Math.min(upper, Math.max(lower, rawZoom)));
  const centerX = (bounds.minX + bounds.maxX) / 2;
  const centerY = (bounds.minY + bounds.maxY) / 2;
  return {
    x: Math.round((safe.left + safe.right) / 2 - centerX * zoom),
    y: Math.round((safe.top + safe.bottom) / 2 - centerY * zoom),
    zoom,
  };
}

/**
 * Brings a single node cleanly into the safe viewport without resetting zoom:
 * - zooms up to at least `minZoom` when zoomed out, preserving higher user zoom;
 * - keeps the node stationary if it already sits inside the safe box;
 * - otherwise shifts minimally so it clears the right popover or mobile bottom sheet.
 */
export function focusNodeInSafeArea(
  current: ViewportTransform,
  node: PositionedNode,
  size: ViewportSize,
  insets: SafeInsets,
  minZoom = 1.08,
): ViewportTransform {
  const safe = safeBox(size, insets);
  const targetZoom = clampZoom(Math.max(current.zoom, minZoom));

  // Keep the clicked node anchored at its current screen center when zooming in.
  const currentScreenX = node.cx * current.zoom + current.x;
  const currentScreenY = node.cy * current.zoom + current.y;
  let nextX = currentScreenX - node.cx * targetZoom;
  let nextY = currentScreenY - node.cy * targetZoom;

  const pad = 16;
  const nodeLeft = node.x * targetZoom + nextX - pad;
  const nodeRight = (node.x + node.width) * targetZoom + nextX + pad;
  const nodeTop = node.y * targetZoom + nextY - pad;
  const nodeBottom = (node.y + node.height) * targetZoom + nextY + pad;

  if (nodeRight - nodeLeft > safe.width) {
    nextX = (safe.left + safe.right) / 2 - node.cx * targetZoom;
  } else if (nodeRight > safe.right) {
    nextX -= nodeRight - safe.right;
  } else if (nodeLeft < safe.left) {
    nextX += safe.left - nodeLeft;
  }

  if (nodeBottom - nodeTop > safe.height) {
    nextY = (safe.top + safe.bottom) / 2 - node.cy * targetZoom;
  } else if (nodeBottom > safe.bottom) {
    nextY -= nodeBottom - safe.bottom;
  } else if (nodeTop < safe.top) {
    nextY += safe.top - nodeTop;
  }

  return { x: Math.round(nextX), y: Math.round(nextY), zoom: targetZoom };
}

/** Centers an expanded node and its visible direct children inside the safe viewport. */
export function focusSubtreeInSafeArea(
  nodes: readonly PositionedNode[],
  size: ViewportSize,
  insets: SafeInsets,
  minZoom = 0.78,
  preferredMaxZoom = 1.12,
): ViewportTransform {
  return computeFitViewport(nodes, size, insets, {
    minZoom,
    maxZoom: preferredMaxZoom,
    pad: 32,
  });
}
