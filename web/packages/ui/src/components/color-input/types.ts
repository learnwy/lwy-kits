import type { ControlWiring } from '#ui/components/field';

/**
 * One colour as the browser's picker beside a hex text field. Inside a `Field` the label names
 * the hex field and the picker; outside one, `label` names both ("Stop 2 colour picker").
 */
export interface ColorInputProps extends ControlWiring {
  /** `#rrggbb`. */
  value: string;
  /** Called with a `#rrggbb` colour (lowercase), from a pick or a valid typed hex. */
  onChange: (hex: string) => void;
  /** What the colour is for; both controls' accessible names include it. */
  label?: string;
}
