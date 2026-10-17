export interface MarkdownProps {
  source: string;
  className?: string;
  /**
   * Gives each heading a GitHub-style slug id (deduplicated with `-1`, `-2`, …), so links such as
   * `[Install](#install)` reach it. Off by default.
   */
  headingIds?: boolean;
}
