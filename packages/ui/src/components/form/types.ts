import type { ReactNode } from 'react';

export interface SelectOption {
  value: string;
  label: ReactNode;
}

export interface SelectProps {
  value: string;
  options: SelectOption[];
  onChange: (v: string) => void;
  /** The control's accessible name; a select has no visible label of its own. */
  ariaLabel: string;
}

export interface SwitchProps {
  checked: boolean;
  onChange: (v: boolean) => void;
  /** The visible label, which is also the switch's accessible name. */
  label: ReactNode;
}

export interface DatePickerProps {
  value: string;
  onChange: (v: string) => void;
  workdayOnly?: boolean;
  /** The picker's accessible name (the button shows only the date). */
  ariaLabel: string;
}
