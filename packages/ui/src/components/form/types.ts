import type { ReactNode } from 'react';

export interface SelectOption {
  value: string;
  label: ReactNode;
}

export interface SelectProps {
  value: string;
  options: SelectOption[];
  onChange: (v: string) => void;
  ariaLabel?: string;
}

export interface SwitchProps {
  checked: boolean;
  onChange: (v: boolean) => void;
  label?: ReactNode;
}

export interface DatePickerProps {
  value: string;
  onChange: (v: string) => void;
  workdayOnly?: boolean;
  ariaLabel?: string;
}
