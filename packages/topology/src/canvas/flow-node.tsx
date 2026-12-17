import { Handle, type NodeProps, Position } from '@xyflow/react';
import { type CSSProperties, memo } from 'react';
import type { TopologyFlowNodeType } from './flow-adapter';

const ACTION_SYMBOL: Record<'external' | 'copy' | 'internal' | 'none', string> = {
  external: '↗',
  copy: '⧉',
  internal: '→',
  none: '',
};

/** Custom React Flow radial pill node styled via @learnwy/presentation semantic tokens. */
export const TopologyFlowNode = memo(function TopologyFlowNode({
  data,
}: NodeProps<TopologyFlowNodeType>) {
  const { node } = data;
  const style = {
    '--topo-accent': data.accentColor,
    width: `${data.width}px`,
    height: `${data.height}px`,
  } as CSSProperties;

  return (
    <div
      className="lwy-topology-pill"
      data-kind={node.kind}
      data-selected={data.selected ? 'true' : undefined}
      data-matched={data.matched ? 'true' : undefined}
      data-active-match={data.activeMatch ? 'true' : undefined}
      data-dimmed={data.dimmed ? 'true' : undefined}
      data-expanded={data.expanded ? 'true' : undefined}
      style={style}
      title={node.subtitle ? `${node.label} — ${node.subtitle}` : node.label}
    >
      <Handle
        type="target"
        position={Position.Top}
        className="lwy-topology-handle"
        isConnectable={false}
      />
      <span className="lwy-topology-dot" aria-hidden="true" />
      <span className="lwy-topology-pill-body">
        <span className="lwy-topology-pill-label">{data.displayLabel}</span>
        {node.kind === 'root' && node.subtitle ? (
          <span className="lwy-topology-pill-sub">{node.subtitle}</span>
        ) : null}
      </span>
      {typeof node.count === 'number' && node.kind !== 'leaf' ? (
        <span className="lwy-topology-pill-count">{node.count}</span>
      ) : null}
      {data.expandable ? (
        <span className="lwy-topology-pill-chevron" aria-hidden="true">
          {data.expanded ? '−' : '+'}
        </span>
      ) : data.actionIndicator !== 'none' ? (
        <span className="lwy-topology-pill-glyph" aria-hidden="true">
          {ACTION_SYMBOL[data.actionIndicator]}
        </span>
      ) : null}
      <Handle
        type="source"
        position={Position.Bottom}
        className="lwy-topology-handle"
        isConnectable={false}
      />
    </div>
  );
});
