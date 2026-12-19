import { Button } from '@learnwy/ui';
import type { KeyboardEvent, ReactNode } from 'react';
import type { TopologyLabels, TopologyPillarFilter } from '#topology/contracts';

export interface TopologyToolbarProps {
  readonly labels: TopologyLabels;
  readonly query: string;
  readonly onQueryChange: (next: string) => void;
  readonly matchIndex: number;
  readonly matchTotal: number;
  readonly onPrevMatch: () => void;
  readonly onNextMatch: () => void;
  readonly pillars: readonly TopologyPillarFilter[];
  readonly activePillar: string;
  readonly onPillarChange: (pillarId: string) => void;
  readonly isFullyExpanded: boolean;
  readonly onToggleExpandAll: () => void;
  readonly showMiniMap: boolean;
  readonly onToggleMiniMap: () => void;
  readonly zoomPercent: number;
  readonly onZoomOut: () => void;
  readonly onZoomReset: () => void;
  readonly onZoomIn: () => void;
  readonly onFitView: () => void;
  readonly onCenterRoot: () => void;
  readonly visibleCount: number;
  readonly totalCount: number;
  readonly trailing?: ReactNode;
}

/** Top control bar for search, pillar filtering, expansion toggles, and viewport navigation. */
export function TopologyToolbar(props: TopologyToolbarProps) {
  const { labels } = props;
  const hasQuery = props.query.trim().length > 0;

  const handleKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter' && props.matchTotal > 0) {
      event.preventDefault();
      if (event.shiftKey) props.onPrevMatch();
      else props.onNextMatch();
    } else if (event.key === 'Escape' && hasQuery) {
      event.preventDefault();
      props.onQueryChange('');
    }
  };

  return (
    <div className="lwy-topology-toolbar">
      <div className="lwy-topology-toolbar-row">
        <div className="lwy-topology-search-wrap">
          <input
            type="search"
            className="lwy-topology-search-input"
            value={props.query}
            placeholder={labels.searchPlaceholder}
            aria-label={labels.searchPlaceholder}
            onChange={(event) => props.onQueryChange(event.target.value)}
            onKeyDown={handleKeyDown}
          />
          {hasQuery ? (
            <div className="lwy-topology-match-controls">
              <span
                className="lwy-topology-match-badge"
                data-empty={props.matchTotal === 0 ? 'true' : undefined}
              >
                {props.matchTotal === 0
                  ? labels.emptySearch
                  : labels.matchCounter(props.matchIndex + 1, props.matchTotal)}
              </span>
              {props.matchTotal > 1 ? (
                <>
                  <Button
                    size="sm"
                    variant="ghost"
                    aria-label={labels.previousMatch}
                    onClick={props.onPrevMatch}
                  >
                    ↑
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    aria-label={labels.nextMatch}
                    onClick={props.onNextMatch}
                  >
                    ↓
                  </Button>
                </>
              ) : null}
              <Button
                size="sm"
                variant="ghost"
                aria-label={labels.clearSearch}
                onClick={() => props.onQueryChange('')}
              >
                ×
              </Button>
            </div>
          ) : null}
        </div>

        <div className="lwy-topology-actions-group">
          <span className="lwy-topology-count-pill">
            {labels.nodeCountSummary(props.visibleCount, props.totalCount)}
          </span>
          <Button size="sm" variant="secondary" onClick={props.onToggleExpandAll}>
            {props.isFullyExpanded ? labels.backboneOnly : labels.expandAll}
          </Button>
          <Button
            size="sm"
            variant={props.showMiniMap ? 'primary' : 'secondary'}
            onClick={props.onToggleMiniMap}
          >
            {labels.toggleMiniMap}
          </Button>
          <div className="lwy-topology-zoom-group">
            <Button size="sm" variant="ghost" aria-label={labels.zoomOut} onClick={props.onZoomOut}>
              −
            </Button>
            <Button size="sm" variant="ghost" onClick={props.onZoomReset}>
              {props.zoomPercent}%
            </Button>
            <Button size="sm" variant="ghost" aria-label={labels.zoomIn} onClick={props.onZoomIn}>
              +
            </Button>
          </div>
          <Button size="sm" variant="secondary" onClick={props.onFitView}>
            {labels.fitView}
          </Button>
          <Button size="sm" variant="secondary" onClick={props.onCenterRoot}>
            {labels.centerRoot}
          </Button>
          {props.trailing}
        </div>
      </div>

      {props.pillars.length > 0 ? (
        <fieldset className="lwy-topology-pillars" aria-label={labels.allPillars}>
          <button
            type="button"
            className="lwy-topology-pillar-chip"
            data-active={props.activePillar === 'all' ? 'true' : undefined}
            onClick={() => props.onPillarChange('all')}
          >
            <span>{labels.allPillars}</span>
          </button>
          {props.pillars.map((pillar) => (
            <button
              key={pillar.id}
              type="button"
              className="lwy-topology-pillar-chip"
              data-active={props.activePillar === pillar.id ? 'true' : undefined}
              onClick={() => props.onPillarChange(pillar.id)}
            >
              {pillar.color ? (
                <span
                  className="lwy-topology-pillar-swatch"
                  style={{ backgroundColor: pillar.color }}
                  aria-hidden="true"
                />
              ) : null}
              <span>{pillar.label}</span>
              <span className="lwy-topology-pillar-count">{pillar.count}</span>
            </button>
          ))}
        </fieldset>
      ) : null}
    </div>
  );
}
