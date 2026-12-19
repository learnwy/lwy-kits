import type { ReactNode } from 'react';

export interface DrawerFile {
  label: string;
  active?: boolean;
  onSelect?: () => void;
}

export interface DrawerProps {
  open: boolean;
  onClose: () => void;
  /**
   * Asked before the drawer leaves what it shows: Escape, a backdrop click, the close button, and
   * switching to another of its `files`. `false` (or a promise of it) keeps the drawer as it is.
   * Pass `useUnsavedGuard(dirty).confirmDiscard`. A page that swaps the drawer's subject itself
   * (selecting another row behind it) awaits the same function before it switches.
   */
  confirmClose?: () => boolean | Promise<boolean>;
  title?: ReactNode;
  path?: string;
  files?: DrawerFile[];
  /**
   * The edge the sheet slides from: `end` (default, a detail panel on the right in a left-to-right
   * page) or `start` (a navigation sheet on the left). Logical, so it follows the writing direction.
   */
  side?: DrawerSide;
  /** The dialog element's id, for an opener's `aria-controls`. */
  id?: string;
  /** Extra classes on the dialog element, for the sheet's width and surface. */
  className?: string;
  /** The close button's accessible name; "Close (Esc)" by default. */
  closeLabel?: string;
  children: ReactNode;
}

export type DrawerSide = 'start' | 'end';
