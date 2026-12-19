import { Button } from '#ui/components/button';
import { FieldGroup } from '#ui/components/field-group';
import type { PresetChipsProps } from './types';

/** A pressed chip is outlined and tinted in the accent, so the chosen preset shows as well as it is announced. */
const PRESSED_CHIP =
  'aria-pressed:border-accent aria-pressed:bg-[var(--accent-soft)] aria-pressed:text-fg';

/** Whether a preset is the chosen one, or one of the chosen ones; unset when nothing is chosen. */
function pressedState<Id extends string | number>(
  value: Id | readonly Id[] | undefined,
  id: Id,
): boolean | undefined {
  if (value === undefined) return undefined;
  return Array.isArray(value) ? value.includes(id) : value === id;
}

/**
 * A named row of preset buttons: the speeds, windows, ratios, or examples a reader can apply
 * with one press. It is a `FieldGroup` (its label is the legend, hidden by default) of kit
 * `Button`s. With a `value` each button says whether it is pressed (`aria-pressed`), so a reader
 * hears which preset the input holds; without one they are plain actions. The `segmented`
 * appearance fills the chosen button in a tight strip, for a choice among a few modes.
 */
export function PresetChips<Id extends string | number = string>({
  label,
  labelDisplay = 'hidden',
  items,
  value,
  onChange,
  appearance = 'chips',
  part,
}: PresetChipsProps<Id>) {
  const segmented = appearance === 'segmented';
  return (
    <FieldGroup
      legend={label}
      legendDisplay={labelDisplay}
      appearance={segmented ? 'segmented' : 'plain'}
      layout="row"
      part={part}
    >
      {items.map((item) => {
        const pressed = pressedState(value, item.id);
        return (
          <Button
            key={item.id}
            size="sm"
            variant={segmented ? (pressed ? 'primary' : 'ghost') : 'secondary'}
            aria-pressed={pressed}
            className={segmented ? undefined : PRESSED_CHIP}
            title={item.title}
            data-preset={item.id}
            onClick={() => onChange(item.id)}
          >
            {item.label}
          </Button>
        );
      })}
    </FieldGroup>
  );
}
