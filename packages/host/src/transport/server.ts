import { createHostCallOwner, type HostCallOwner, type HostCallLease } from '#host/call-owner';
import { checkDownloadName, checkHostContent } from '#host/content';
import {
  HOST_PROTOCOL,
  type HostCallInit,
  type HostChannel,
  type HostEvent,
  type HostHandlers,
  type HostMethod,
} from '#host/types';
import {
  type EventMessage,
  type ReplyMessage,
  isCallId,
  isCallKey,
  isMethod,
  isWire,
} from '#host/wire';

/** The shell side: answer requests over a channel and push events. */
export function createHostServer(
  channel: HostChannel,
  handlers: HostHandlers,
  owner?: HostCallOwner,
): { emit(event: HostEvent): void; close(): void } {
  const owned = owner ?? createHostCallOwner();
  const generation = owned.open();
  let closed = false;
  let unsubscribe = () => {
    /* replaced below by channel.subscribe */
  };
  const close = () => {
    closed = true;
    unsubscribe();
    generation.close();
    if (!owner) owned.close();
  };
  unsubscribe = channel.subscribe((message) => {
    if (closed || !isWire(message)) return;
    if (message.kind === 'cancel') {
      if (isCallId(message.id) && isCallKey(message.callKey))
        generation.cancel(message.id, message.callKey);
      return;
    }
    if (message.kind !== 'request') return;
    const { id, callKey } = message;
    if (!isCallId(id)) return;
    const reply = (ok: boolean, result?: unknown, error?: string) => {
      if (closed) return;
      const out: ReplyMessage = {
        lwyHost: HOST_PROTOCOL,
        kind: 'reply',
        id,
        ok,
        result,
        error,
        ...(isCallKey(callKey) && message.method === 'call' ? { callKey } : {}),
      };
      try {
        channel.send(out);
      } catch {
        close();
      }
    };
    if (
      !isMethod(message.method) ||
      !Array.isArray(message.args) ||
      (callKey !== undefined && (message.method !== 'call' || !isCallKey(callKey)))
    ) {
      reply(false, undefined, 'unknown host method');
      return;
    }
    let lease: HostCallLease | undefined;
    try {
      if (message.method === 'call') lease = generation.begin(id, callKey);
    } catch {
      reply(false, undefined, 'host call unavailable');
      return;
    }
    dispatch(handlers, message.method, message.args, lease?.signal)
      .then(
        (result) => {
          if (!lease || lease.eligible()) reply(true, result);
        },
        (error: unknown) => {
          if (!lease || lease.eligible())
            reply(false, undefined, error instanceof Error ? error.message : String(error));
        },
      )
      .finally(() => lease?.finish());
  });
  if (closed) unsubscribe();
  return {
    emit(event) {
      if (closed) return;
      const out: EventMessage = { lwyHost: HOST_PROTOCOL, kind: 'event', event };
      channel.send(out);
    },
    close,
  };
}

function str(value: unknown, what: string): string {
  if (typeof value !== 'string') throw new Error(`${what} must be a string`);
  return value;
}

async function dispatch(
  handlers: HostHandlers,
  method: HostMethod,
  args: unknown[],
  signal?: AbortSignal,
): Promise<unknown> {
  switch (method) {
    case 'presentation':
      return handlers.presentation();
    case 'call': {
      const init = (args[1] ?? {}) as HostCallInit;
      if (typeof init !== 'object' || init === null) throw new Error('call init must be an object');
      return handlers.call(str(args[0], 'path'), init, signal ? { signal } : undefined);
    }
    case 'store.get':
      return handlers.storeGet(str(args[0], 'key'));
    case 'store.set':
      return handlers.storeSet(str(args[0], 'key'), args[1]);
    case 'store.delete':
      return handlers.storeDelete(str(args[0], 'key'));
    case 'notify':
      return handlers.notify(
        str(args[0], 'title'),
        args[1] === undefined ? undefined : str(args[1], 'body'),
      );
    case 'open':
      return handlers.open(str(args[0], 'url'));
    case 'clipboard.write':
      return handlers.clipboardWrite(checkHostContent(args[0]));
    case 'download':
      return handlers.download(checkDownloadName(args[0]), checkHostContent(args[1]));
    default: {
      // A method added to the Rust contract fails to compile here until it is dispatched.
      const unhandled: never = method;
      throw new Error(`unknown host method ${String(unhandled)}`);
    }
  }
}
