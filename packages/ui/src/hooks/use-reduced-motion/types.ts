/**
 * The reader's reduced-motion preference as an external store: `browserMotion` reads the
 * `prefers-reduced-motion` media query; a test or preview passes its own.
 */
export interface MotionPreference {
  /** Whether the reader currently asks for reduced motion. */
  reduced(): boolean;
  /** Calls `onChange` whenever the preference changes; returns the unsubscribe. */
  subscribe(onChange: () => void): () => void;
}
