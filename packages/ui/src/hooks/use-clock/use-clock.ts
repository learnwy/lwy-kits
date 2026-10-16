import { createContext, useContext } from 'react';

/** The source of the current time, in Unix milliseconds. */
export interface Clock {
  now(): number;
}

/**
 * The browser's clock: the one place an app reads the ambient time (code rule 4, the
 * `no-ambient-clock` lint). Pages and components take a `Clock` through `useClock` or a
 * parameter, so a test injects a fixed one.
 */
// biome-ignore lint/plugin: the clock's owner is where the ambient time is read
export const systemClock: Clock = { now: () => Date.now() };

const ClockContext = createContext<Clock>(systemClock);

/** Provides a clock to the tree below it; tests and previews pass a fixed one. */
export const ClockProvider = ClockContext.Provider;

/** The clock the surrounding host provides (the system clock unless a provider overrides it). */
export function useClock(): Clock {
  return useContext(ClockContext);
}
