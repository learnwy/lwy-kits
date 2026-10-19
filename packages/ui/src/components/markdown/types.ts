export interface MarkdownProps {
  source: string;
  className?: string;
  /**
   * Gives each heading a GitHub-style slug id (deduplicated with `-1`, `-2`, …), so links such as
   * `[Install](#install)` reach it. Off by default.
   */
  headingIds?: boolean;
  /**
   * Levels added to every heading, so embedded content sits under the page's own headings
   * (`1` turns `#` into an `h2`); capped at `h6`. Default 0.
   */
  headingOffset?: number;
}
