import type { FieldGroupAppearance, FieldGroupLayout, FieldGroupProps } from './types';

const APPEARANCE: Readonly<Record<FieldGroupAppearance, string>> = {
  plain: 'border-0 p-0',
  boxed: 'rounded-[var(--radius-sm)] border border-border p-3',
  segmented: 'w-fit max-w-full rounded-[var(--radius-sm)] border border-border bg-panel-2 p-0.5',
};

/** A visible legend: on the box's edge when boxed, a small heading above the fields otherwise. */
const LEGEND: Readonly<Record<FieldGroupAppearance, string>> = {
  plain: 'mb-2 p-0 text-fs-3 font-semibold text-fg-dim',
  boxed: 'px-1 text-fs-4 font-semibold',
  segmented: 'mb-2 p-0 text-fs-3 font-semibold text-fg-dim',
};

const LAYOUT: Readonly<Record<FieldGroupLayout, string>> = {
  stack: 'flex-col gap-3',
  row: 'flex-wrap items-center gap-2',
};

/** The buttons of a segmented strip sit close together. */
const SEGMENTED_LAYOUT = 'flex-wrap items-center gap-0.5';

/**
 * A named group of related controls: a native `fieldset` whose `legend` names the group, so a
 * screen reader announces it with each control inside ("Smallest screen, Base size"). `boxed`
 * draws the border with the legend on it, for parallel groups such as two ends of a range;
 * `segmented` draws a tight strip around a row of mode buttons; `plain` only groups. `disabled`
 * disables every control inside. The legend keeps the caller's case.
 */
export function FieldGroup({
  legend,
  legendDisplay = 'visible',
  appearance = 'plain',
  layout = 'stack',
  disabled,
  part,
  children,
}: FieldGroupProps) {
  const legendClass = legendDisplay === 'hidden' ? 'sr-only' : LEGEND[appearance];
  const flow = appearance === 'segmented' ? SEGMENTED_LAYOUT : LAYOUT[layout];
  return (
    <fieldset
      data-part={part}
      disabled={disabled}
      className={`relative m-0 flex min-w-0 disabled:opacity-50 ${flow} ${APPEARANCE[appearance]}`}
    >
      <legend className={legendClass}>{legend}</legend>
      {children}
    </fieldset>
  );
}
