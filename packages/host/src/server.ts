import { checkDownloadName, checkHostContent } from './content';
import {
  HOST_PROTOCOL,
  type HostCallInit,
  type HostChannel,
  type HostEvent,
  type HostHandlers,
  type HostMethod,
} from './types';
import { type EventMessage, type ReplyMessage, isMethod, isWire } from './wire';

/** The shell side: answer requests over a channel and push events. */
export function createHostServer(
  channel: HostChannel,
  handlers: HostHandlers,
): { emit(event: HostEvent): void; close(): void } {
  const unsubscribe = channel.subscribe((message) => {
    if (!isWire(message) || message.kind !== 'request') return;
    const { id } = message;
    const reply = (ok: boolean, result?: unknown, error?: string) => {
      const out: ReplyMessage = { lwyHost: HOST_PROTOCOL, kind: 'reply', id, ok, result, error };
      channel.send(out);
    };
    if (typeof id !== 'number' || !isMethod(message.method) || !Array.isArray(message.args)) {
      if (typeof id === 'number') reply(false, undefined, 'unknown host method');
      return;
    }
    dispatch(handlers, message.method, message.args).then(
      (result) => reply(true, result),
      (error: unknown) =>
        reply(false, undefined, error instanceof Error ? error.message : String(error)),
    );
  });
  return {
    emit(event) {
      const out: EventMessage = { lwyHost: HOST_PROTOCOL, kind: 'event', event };
      channel.send(out);
    },
    close: unsubscribe,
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
): Promise<unknown> {
  switch (method) {
    case 'presentation':
      return handlers.presentation();
    case 'call': {
      const init = (args[1] ?? {}) as HostCallInit;
      if (typeof init !== 'object' || init === null) throw new Error('call init must be an object');
      return handlers.call(str(args[0], 'path'), init);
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
