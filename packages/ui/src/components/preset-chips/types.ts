import type { ReactNode } from 'react';

/** One preset: the value it stands for, and what its button shows. */
export interface PresetChip<Id extends string | number = string> {
  id: Id;
  /** The button's text (or a swatch and text) in the page's language. */
  label: ReactNode;
  /** A tooltip that says more than the label. */
  title?: string;
}

/**
 * `chips`, a wrapping row of small buttons (presets, examples, toggles); `segmented`, a tight
 * strip whose chosen button is filled, for picking one of a few modes.
 */
export type PresetChipsAppearance = 'chips' | 'segmented';

export interface PresetChipsProps<Id extends string | number = string> {
  /** Names the row for assistive technology (the group's legend). */
  label: string;
  /** `hidden` (the default) keeps the label for assistive technology only. */
  labelDisplay?: 'visible' | 'hidden';
  items: readonly PresetChip<Id>[];
  /**
   * The chosen preset, or the chosen presets of a row where several can be on. Each button then
   * says whether it is pressed. Unset, the buttons are plain actions with no pressed state.
   */
  value?: Id | readonly Id[];
  /** Called with the preset the reader pressed. */
  onChange: (id: Id) => void;
  /** `chips` by default. */
  appearance?: PresetChipsAppearance;
  /** A `data-part` hook for the page's browser tests; each button carries `data-preset`. */
  part?: string;
}
