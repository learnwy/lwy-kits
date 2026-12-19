import type { ReactNode } from 'react';

export interface PageHeaderProps {
  /**
   * The page heading. The kit owns no wording: a product passes the same title its navigation
   * shows for the page (the web app resolves it from the feature's registry id).
   */
  title: ReactNode;
  /** One line under the heading. */
  subtitle?: ReactNode;
  /** Controls beside the heading, such as a status pill or a boundary picker. */
  actions?: ReactNode;
}
