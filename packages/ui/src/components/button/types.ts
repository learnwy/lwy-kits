import type { ButtonHTMLAttributes, ReactNode } from 'react';
import type { IconName } from '#ui/components/icon';

/**
 * `primary` for the one main action of a view, `secondary` for the others, `ghost` for
 * low-emphasis actions in toolbars and rows, `danger` for a destructive action.
 */
export type ButtonVariant = 'primary' | 'secondary' | 'ghost' | 'danger';

export type ButtonSize = 'sm' | 'md';

type NativeButton = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'type' | 'children'>;

interface ButtonBase extends NativeButton {
  variant?: ButtonVariant;
  size?: ButtonSize;
  /** `button` unless the button submits or resets a form. */
  type?: 'button' | 'submit' | 'reset';
  /** A leading icon from the kit's vocabulary. */
  icon?: IconName;
  /** Shows a spinner, marks the button busy, and disables it until the work ends. */
  loading?: boolean;
}

interface LabelledButton extends ButtonBase {
  children: ReactNode;
}

interface IconOnlyButton extends ButtonBase {
  children?: undefined;
  icon: IconName;
  /** The accessible name of a button that shows only its icon (also its tooltip). */
  label: string;
}

/** A button with visible text, or an icon-only button that must carry a `label`. */
export type ButtonProps = LabelledButton | IconOnlyButton;
