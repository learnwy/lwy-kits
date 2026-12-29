import type { ReactNode, RefObject } from 'react';

export type DialogSize = 'sm' | 'md' | 'lg' | 'xl';

export interface DialogProps {
  open: boolean;
  /** Called on Escape, a click on the backdrop (unless `dismissible` is false), or a close. */
  onClose: () => void;
  /** The heading; it names the dialog. */
  title: ReactNode;
  /** A sentence under the title; it describes the dialog. */
  description?: ReactNode;
  children?: ReactNode;
  /** The action row at the bottom, usually `Button`s with the main action last. */
  actions?: ReactNode;
  /** The element focused on open; the first focusable element otherwise. */
  initialFocus?: RefObject<HTMLElement | null>;
  /** Whether a click on the backdrop closes the dialog (Escape always does). Default true. */
  dismissible?: boolean;
  /** Width preset (`sm` = 380px, `md` = 480px default, `lg` = 680px, `xl` = 860px). */
  size?: DialogSize;
  /** Render an explicit top-right close icon button in the header (default false). */
  showCloseButton?: boolean;
}

export interface ConfirmOptions {
  title: ReactNode;
  message?: ReactNode;
  /** The confirming action's text; "OK" by default. */
  confirmLabel?: string;
  /** The cancelling action's text; "Cancel" by default. */
  cancelLabel?: string;
  /** `danger` styles the confirming action as destructive and focuses Cancel first. */
  tone?: 'default' | 'danger';
}

export interface PromptOptions extends Omit<ConfirmOptions, 'tone'> {
  /** The text field's label. */
  label: string;
  initialValue?: string;
  placeholder?: string;
  /** Returns the error to show for a value, or `null` when it is acceptable. */
  validate?: (value: string) => string | null;
}

export interface ConfirmApi {
  /** Resolves `true` when confirmed, `false` when cancelled, dismissed, or replaced. */
  confirm: (options: ConfirmOptions) => Promise<boolean>;
  /** Resolves the entered text, or `null` when cancelled, dismissed, or replaced. */
  prompt: (options: PromptOptions) => Promise<string | null>;
  /** The dialog to render while a question is open; render it once, anywhere in the tree. */
  dialog: ReactNode;
}
