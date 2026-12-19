import { useCallback, useEffect, useState } from 'react';
import { type CivilDay, civilDayIn } from '@learnwy/presentation';
import { useLocaleSettings } from '#ui/hooks/use-locale-settings';
import { useClock } from './use-clock';

/** How often `useNow` and `useTickingNow` reread the clock. */
export interface NowOptions {
  /** Milliseconds between rereads while `running`, or `'frame'` for every animation frame. */
  everyMs: number | 'frame';
  /**
   * Whether the interval runs (default `true`). Stopped, the time is still read on mount, when
   * this turns on, and whenever the tab becomes visible again.
   */
  running?: boolean;
}

/** How often `useToday` rereads the clock. */
export interface TodayOptions {
  /** Milliseconds between rereads (default a minute, so "today" moves on at midnight). */
  everyMs?: number;
}

const DAY_TICK_MS = 60_000;

/** Calls `read` every `everyMs` (or animation frame) until the returned stop is called. */
function repeat(read: () => void, everyMs: number | 'frame'): () => void {
  if (everyMs !== 'frame') {
    const timer = setInterval(read, everyMs);
    return () => clearInterval(timer);
  }
  let frame = 0;
  const tick = () => {
    read();
    frame = requestAnimationFrame(tick);
  };
  frame = requestAnimationFrame(tick);
  return () => cancelAnimationFrame(frame);
}

/**
 * Calls `read` now, every `everyMs` while `running`, and whenever the tab becomes visible again
 * (a throttled or sleeping background tab loses ticks, so its first visible frame rereads).
 */
function useRereads(read: () => void, everyMs: number | 'frame', running: boolean) {
  useEffect(() => {
    read();
    const stop = running ? repeat(read, everyMs) : undefined;
    document.addEventListener('visibilitychange', read);
    return () => {
      stop?.();
      document.removeEventListener('visibilitychange', read);
    };
  }, [read, everyMs, running]);
}

/**
 * The injected clock's time (`useClock`) and a `refresh` that reads it at once, for a press
 * that starts or stops something: `refresh()` returns the instant it stored, so the press and
 * the next render agree. The time is reread every `everyMs` while `running` and whenever the tab
 * becomes visible again. Ticks only prompt a reread: a page that derives everything from
 * instants loses ticks in a throttled tab, never time.
 */
export function useTickingNow(options: NowOptions): readonly [now: number, refresh: () => number] {
  const { everyMs, running = true } = options;
  const clock = useClock();
  const [now, setNow] = useState(() => clock.now());
  const read = useCallback(() => setNow(clock.now()), [clock]);
  useRereads(read, everyMs, running);
  const refresh = useCallback(() => {
    const value = clock.now();
    setNow(value);
    return value;
  }, [clock]);
  return [now, refresh];
}

/** The injected clock's time, reread as `useTickingNow` rereads it; see there. */
export function useNow(options: NowOptions): number {
  return useTickingNow(options)[0];
}

/**
 * Today on the wall clock of the person's time zone (`useLocaleSettings().timeZone`, from the
 * injected clock): reread every minute and whenever the tab becomes visible, so a page left open
 * past midnight moves on, and at once when the zone setting changes.
 */
export function useToday(options: TodayOptions = {}): CivilDay {
  const { everyMs = DAY_TICK_MS } = options;
  const { timeZone } = useLocaleSettings();
  const clock = useClock();
  const [today, setToday] = useState<CivilDay>(() => civilDayIn(clock.now(), timeZone));
  const read = useCallback(() => setToday(civilDayIn(clock.now(), timeZone)), [clock, timeZone]);
  useRereads(read, everyMs, true);
  return today;
}
