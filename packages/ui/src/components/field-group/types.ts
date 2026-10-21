import type { ReactNode } from 'react';

/** How a group frames its fields: `plain`, no box; `boxed`, a border with the legend on it. */
export type FieldGroupAppearance = 'plain' | 'boxed';

/** How the fields inside a group flow: `stack`, one under another; `row`, side by side, wrapping. */
export type FieldGroupLayout = 'stack' | 'row';

export interface FieldGroupProps {
  /** Names the group: assistive technology reads it before each control inside. */
  legend: ReactNode;
  /** `hidden` keeps the legend for assistive technology only; `visible` by default. */
  legendDisplay?: 'visible' | 'hidden';
  /** `plain` by default. */
  appearance?: FieldGroupAppearance;
  /** `stack` by default. */
  layout?: FieldGroupLayout;
  /** A `data-part` hook for the page's browser tests. */
  part?: string;
  /** The grouped controls, usually `Field`s, `Switch`es, or buttons. */
  children: ReactNode;
}
