// A page's Web Audio context, owned from a reader's first press to the page's end. Browsers start
// audio only from a user gesture, so the context is made lazily on the first `acquire` (called
// from a press) and resumed when the browser suspended it; `close` ends it. No React.

/** Makes the audio context on a reader's press; `null` where the browser has no Web Audio. */
export type AudioContextFactory = () => AudioContext | null;

/** The browser's Web Audio, or `null` where it has none. */
export const browserAudio: AudioContextFactory = () =>
  typeof AudioContext === 'undefined' ? null : new AudioContext();

/** One audio context, made on demand and closed once. */
export interface AudioOwner {
  /**
   * The context, made on the first call and resumed if the browser suspended it; call it from a
   * press. `null` where there is no Web Audio (asked again on the next call).
   */
  acquire(): AudioContext | null;
  /** The context made so far, without making or resuming one. */
  current(): AudioContext | null;
  /** Closes the context; the next `acquire` makes a new one. */
  close(): void;
}

/** An owner of the audio context `factory` makes (the browser's by default). */
export function createAudioOwner(factory: AudioContextFactory = browserAudio): AudioOwner {
  let context: AudioContext | null = null;
  return {
    acquire() {
      context ??= factory();
      if (context?.state === 'suspended') void context.resume();
      return context;
    },
    current: () => context,
    close() {
      void context?.close();
      context = null;
    },
  };
}
