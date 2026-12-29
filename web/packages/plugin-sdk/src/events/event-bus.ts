import type { PluginEventMap, PluginEventType } from '#plugin-sdk/contracts';
import { useEffect, useRef } from 'react';

export type PluginEventListener<K extends PluginEventType> = (payload: PluginEventMap[K]) => void;

/** Typed pub/sub event bus bridging the host shell and a mounted same-tree plugin. */
export interface PluginEventBus {
  emit<K extends PluginEventType>(type: K, payload: PluginEventMap[K]): void;
  on<K extends PluginEventType>(type: K, listener: PluginEventListener<K>): () => void;
}

/** Create an isolated typed event bus instance for one mounted plugin. */
export function createPluginEventBus(): PluginEventBus {
  const listeners = new Map<PluginEventType, Set<(payload: never) => void>>();

  return {
    emit(type, payload) {
      const bucket = listeners.get(type);
      if (!bucket) return;
      for (const fn of [...bucket]) {
        (fn as PluginEventListener<typeof type>)(payload);
      }
    },
    on(type, listener) {
      let bucket = listeners.get(type);
      if (!bucket) {
        bucket = new Set();
        listeners.set(type, bucket);
      }
      const wrapped = listener as unknown as (payload: never) => void;
      bucket.add(wrapped);
      return () => {
        bucket?.delete(wrapped);
      };
    },
  };
}

/** Subscribe to a typed event on the provided {@link PluginEventBus}. */
export function useBusEvent<K extends PluginEventType>(
  bus: PluginEventBus,
  type: K,
  listener: PluginEventListener<K>,
): void {
  const ref = useRef(listener);
  ref.current = listener;
  useEffect(() => {
    return bus.on(type, (payload) => ref.current(payload));
  }, [bus, type]);
}
