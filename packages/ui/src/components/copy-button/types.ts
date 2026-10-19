import type { ClipboardOutcome, EffectOptions } from '#ui/effects';
import type { ButtonSize, ButtonVariant } from '#ui/components/button';

export interface CopyButtonProps {
  /** The text to copy, or a function that produces it at click time. */
  text: string | (() => string);
  /** The idle label; "Copy" from the kit catalog by default. */
  label?: string;
  /** Called with each attempt's outcome. */
  onOutcome?: (outcome: ClipboardOutcome) => void;
  disabled?: boolean;
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** The host to fall back to (see `copyText`). */
  host?: EffectOptions['host'];
}
