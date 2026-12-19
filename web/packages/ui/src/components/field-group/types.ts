import type { ReactNode } from 'react';

/**
 * How a group frames its fields: `plain`, no box; `boxed`, a border with the legend on it;
 * `segmented`, a tight bordered strip as wide as its controls, for a row of buttons that pick
 * one of a few modes (its legend is usually hidden).
 */
export type FieldGroupAppearance = 'plain' | 'boxed' | 'segmented';

/** How the fields inside a group flow: `stack`, one under another; `row`, side by side, wrapping. */
export type FieldGroupLayout = 'stack' | 'row';

export interface FieldGroupProps {
  /** Names the group: assistive technology reads it before each control inside. */
  legend: ReactNode;
  /** `hidden` keeps the legend for assistive technology only; `visible` by default. */
  legendDisplay?: 'visible' | 'hidden';
  /** `plain` by default. */
  appearance?: FieldGroupAppearance;
  /** `stack` by default; a `segmented` group is always a row. */
  layout?: FieldGroupLayout;
  /** Disables every control inside at once (the native `fieldset` behaviour) and dims the group. */
  disabled?: boolean;
  /** A `data-part` hook for the page's browser tests. */
  part?: string;
  /** The grouped controls, usually `Field`s, `Switch`es, or buttons. */
  children: ReactNode;
}
