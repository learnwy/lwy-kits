import {
  Background,
  BackgroundVariant,
  type Edge,
  MiniMap,
  type NodeMouseHandler,
  ReactFlow,
  ReactFlowProvider,
  useReactFlow,
} from '@xyflow/react';
import { useCallback, useEffect, useRef } from 'react';
import {
  computeFitViewport,
  computeSafeInsets,
  focusNodeInSafeArea,
  focusSubtreeInSafeArea,
  MAX_ZOOM,
  MIN_ZOOM,
  type PositionedNode,
  type ViewportSize,
} from '#topology/layout';
import type { TopologyFlowNodeType } from './flow-adapter';
import { TopologyFlowNode } from './flow-node';

/** Command payload without sequence number. */
export type ViewportCommandPayload =
  | { readonly kind: 'fit' }
  | { readonly kind: 'center-root' }
  | { readonly kind: 'zoom-in' }
  | { readonly kind: 'zoom-out' }
  | { readonly kind: 'zoom-reset' }
  | {
      readonly kind: 'focus-node';
      readonly nodeId: string;
      readonly hasPopover: boolean;
    }
  | {
      readonly kind: 'focus-subtree';
      readonly nodeIds: readonly string[];
      readonly hasPopover: boolean;
    };

/** Imperative viewport command triggered by toolbar actions, expansion, or node clicks. */
export type ViewportCommand = ViewportCommandPayload & { readonly seq: number };

const NODE_TYPES = { topologyPill: TopologyFlowNode };

interface InnerCanvasProps {
  readonly flowNodes: TopologyFlowNodeType[];
  readonly flowEdges: Edge[];
  readonly positionedById: ReadonlyMap<string, PositionedNode>;
  readonly positionedList: readonly PositionedNode[];
  readonly showMiniMap: boolean;
  readonly hasPopover: boolean;
  readonly command: ViewportCommand;
  readonly onNodeSelect: (nodeId: string) => void;
  readonly onPaneClear: () => void;
  readonly onZoomChange: (zoom: number) => void;
}

function readContainerSize(el: HTMLDivElement | null): ViewportSize {
  if (!el) return { width: 960, height: 600 };
  const rect = el.getBoundingClientRect();
  return {
    width: Math.max(320, Math.round(rect.width)),
    height: Math.max(260, Math.round(rect.height)),
  };
}

function InnerCanvas({
  flowNodes,
  flowEdges,
  positionedById,
  positionedList,
  showMiniMap,
  hasPopover,
  command,
  onNodeSelect,
  onPaneClear,
  onZoomChange,
}: InnerCanvasProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const { getViewport, setViewport, zoomIn, zoomOut } = useReactFlow<TopologyFlowNodeType, Edge>();
  const lastSeqRef = useRef(-1);

  const runCommand = useCallback(
    (cmd: ViewportCommand) => {
      const size = readContainerSize(containerRef.current);
      if (cmd.kind === 'zoom-in') {
        void zoomIn({ duration: 180 });
        return;
      }
      if (cmd.kind === 'zoom-out') {
        void zoomOut({ duration: 180 });
        return;
      }
      if (cmd.kind === 'zoom-reset') {
        const root = positionedList.find((item) => item.data.kind === 'root');
        const insets = computeSafeInsets(size, hasPopover);
        const target = root
          ? focusNodeInSafeArea({ x: 0, y: 0, zoom: 1 }, root, size, insets, 1)
          : { x: Math.round(size.width / 2), y: Math.round(size.height / 2), zoom: 1 };
        void setViewport(target, { duration: 220 });
        onZoomChange(target.zoom);
        return;
      }
      if (cmd.kind === 'fit') {
        const insets = computeSafeInsets(size, hasPopover);
        const next = computeFitViewport(positionedList, size, insets, { maxZoom: 1.06 });
        void setViewport(next, { duration: 240 });
        onZoomChange(next.zoom);
        return;
      }
      if (cmd.kind === 'center-root') {
        const root = positionedList.find((item) => item.data.kind === 'root');
        const insets = computeSafeInsets(size, hasPopover);
        if (!root) return;
        const next = focusNodeInSafeArea(getViewport(), root, size, insets, 0.96);
        void setViewport(next, { duration: 240 });
        onZoomChange(next.zoom);
        return;
      }
      if (cmd.kind === 'focus-node') {
        const node = positionedById.get(cmd.nodeId);
        if (!node) return;
        const insets = computeSafeInsets(size, cmd.hasPopover);
        const next = focusNodeInSafeArea(getViewport(), node, size, insets, 1.08);
        void setViewport(next, { duration: 220 });
        onZoomChange(next.zoom);
        return;
      }
      if (cmd.kind === 'focus-subtree') {
        const subset = cmd.nodeIds
          .map((id) => positionedById.get(id))
          .filter((item): item is PositionedNode => item !== undefined);
        if (subset.length === 0) return;
        const insets = computeSafeInsets(size, cmd.hasPopover);
        const next = focusSubtreeInSafeArea(subset, size, insets);
        void setViewport(next, { duration: 240 });
        onZoomChange(next.zoom);
      }
    },
    [
      getViewport,
      hasPopover,
      onZoomChange,
      positionedById,
      positionedList,
      setViewport,
      zoomIn,
      zoomOut,
    ],
  );

  useEffect(() => {
    if (command.seq === lastSeqRef.current) return;
    lastSeqRef.current = command.seq;
    const frame = requestAnimationFrame(() => runCommand(command));
    return () => cancelAnimationFrame(frame);
  }, [command, runCommand]);

  const handleNodeClick: NodeMouseHandler<TopologyFlowNodeType> = useCallback(
    (_event, node) => {
      onNodeSelect(node.id);
    },
    [onNodeSelect],
  );

  const miniMapNodeColor = useCallback((node: TopologyFlowNodeType) => {
    if (node.data.dimmed) return 'var(--border, #cbd5e1)';
    return node.data.accentColor;
  }, []);

  return (
    <div ref={containerRef} className="lwy-topology-canvas-host">
      <ReactFlow<TopologyFlowNodeType, Edge>
        nodes={flowNodes}
        edges={flowEdges}
        nodeTypes={NODE_TYPES}
        minZoom={MIN_ZOOM}
        maxZoom={MAX_ZOOM}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable
        panOnDrag
        zoomOnScroll
        zoomOnPinch
        zoomOnDoubleClick={false}
        proOptions={{ hideAttribution: true }}
        onNodeClick={handleNodeClick}
        onPaneClick={onPaneClear}
        onMoveEnd={(_event, viewport) => onZoomChange(viewport.zoom)}
      >
        <Background
          variant={BackgroundVariant.Dots}
          gap={22}
          size={1.2}
          color="var(--border, rgba(148, 163, 184, 0.35))"
        />
        {showMiniMap ? (
          <MiniMap<TopologyFlowNodeType>
            pannable
            zoomable
            nodeColor={miniMapNodeColor}
            maskColor="var(--topo-minimap-mask, rgba(15, 23, 42, 0.08))"
            className="lwy-topology-minimap"
          />
        ) : null}
      </ReactFlow>
    </div>
  );
}

/** React Flow provider + interactive radial topology viewport. */
export function TopologyCanvas(props: InnerCanvasProps) {
  return (
    <ReactFlowProvider>
      <InnerCanvas {...props} />
    </ReactFlowProvider>
  );
}
