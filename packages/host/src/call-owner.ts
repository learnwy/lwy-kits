/** A charged call: cancellation revokes delivery; only actual settlement returns capacity. */
export interface HostCallLease {
  signal: AbortSignal;
  eligible(): boolean;
  finish(): void;
}

/** One document's identity and delivery lifetime within a stable host execution owner. */
export interface HostCallGeneration {
  begin(id: number, callKey?: string): HostCallLease;
  cancel(id: number, callKey: string): void;
  close(): void;
}

/** Share across iframe/controller replacements; close only when the host attachment ends. */
export interface HostCallOwner {
  open(): HostCallGeneration;
  close(): void;
}

/** Bounded execution across document generations, including cancelled noncooperative work. */
export function createHostCallOwner(
  options: { capacity?: number; timeoutMs?: number } = {},
): HostCallOwner {
  const capacity = options.capacity ?? 64;
  const timeoutMs = options.timeoutMs ?? 60_000;
  if (
    !Number.isSafeInteger(capacity) ||
    capacity < 1 ||
    !Number.isFinite(timeoutMs) ||
    timeoutMs <= 0
  )
    throw new Error('invalid host call policy');
  const executing = new Set<() => void>();
  let closed = false;
  return {
    open() {
      let retired = false;
      const calls = new Map<number, { key?: string; abort(): void }>();
      return {
        begin(id, callKey) {
          if (closed || retired) throw new Error('host closed');
          if (calls.has(id)) throw new Error('duplicate host call');
          if (executing.size >= capacity) throw new Error('host call capacity reached');
          const controller = new AbortController();
          let finished = false;
          const abort = () => {
            clearTimeout(timer);
            controller.abort();
          };
          const timer = setTimeout(abort, timeoutMs);
          calls.set(id, { key: callKey, abort });
          executing.add(abort);
          return {
            signal: controller.signal,
            eligible: () => !closed && !retired && !controller.signal.aborted,
            finish() {
              if (finished) return;
              finished = true;
              clearTimeout(timer);
              calls.delete(id);
              executing.delete(abort);
            },
          };
        },
        cancel(id, key) {
          const call = calls.get(id);
          if (call?.key === key) call.abort();
        },
        close() {
          retired = true;
          for (const call of calls.values()) call.abort();
        },
      };
    },
    close() {
      closed = true;
      for (const abort of executing) abort();
    },
  };
}
