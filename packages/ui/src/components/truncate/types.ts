export interface TruncateProps {
  /** The full text; it is shown cut to the available width and kept whole in the DOM and title. */
  text: string;
  /** Monospace, for paths, ids, and hashes. */
  mono?: boolean;
  className?: string;
}
