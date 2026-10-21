import type { FieldGroupAppearance, FieldGroupLayout, FieldGroupProps } from './types';

const APPEARANCE: Readonly<Record<FieldGroupAppearance, string>> = {
  plain: 'border-0 p-0',
  boxed: 'rounded-[var(--radius-sm)] border border-border p-3',
};

/** A visible legend: on the box's edge when boxed, a small heading above the fields otherwise. */
const LEGEND: Readonly<Record<FieldGroupAppearance, string>> = {
  plain: 'mb-2 p-0 text-fs-3 font-semibold text-fg-dim',
  boxed: 'px-1 text-fs-4 font-semibold',
};

const LAYOUT: Readonly<Record<FieldGroupLayout, string>> = {
  stack: 'flex-col gap-3',
  row: 'flex-wrap items-center gap-2',
};

/**
 * A named group of related controls: a native `fieldset` whose `legend` names the group, so a
 * screen reader announces it with each control inside ("Smallest screen, Base size"). `boxed`
 * draws the border with the legend on it, for parallel groups such as two ends of a range;
 * `plain` only groups. The legend keeps the caller's case.
 */
export function FieldGroup({
  legend,
  legendDisplay = 'visible',
  appearance = 'plain',
  layout = 'stack',
  part,
  children,
}: FieldGroupProps) {
  const legendClass = legendDisplay === 'hidden' ? 'sr-only' : LEGEND[appearance];
  return (
    <fieldset
      data-part={part}
      className={`relative m-0 flex min-w-0 ${LAYOUT[layout]} ${APPEARANCE[appearance]}`}
    >
      <legend className={legendClass}>{legend}</legend>
      {children}
    </fieldset>
  );
}
