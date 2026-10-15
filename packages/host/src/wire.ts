/** Wire messages shared by the client and server halves; internal to this package. */

import { HOST_METHODS, HOST_PROTOCOL, type HostEvent, type HostMethod } from './types';

export interface RequestMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'request';
  id: number;
  method: HostMethod;
  args: unknown[];
}
export interface ReplyMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'reply';
  id: number;
  ok: boolean;
  result?: unknown;
  error?: string;
}
export interface EventMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'event';
  event: HostEvent;
}
export type WireMessage = RequestMessage | ReplyMessage | EventMessage;

export function isWire(value: unknown): value is WireMessage {
  return (
    typeof value === 'object' &&
    value !== null &&
    (value as { lwyHost?: unknown }).lwyHost === HOST_PROTOCOL &&
    typeof (value as { kind?: unknown }).kind === 'string'
  );
}

export function isMethod(value: unknown): value is HostMethod {
  return typeof value === 'string' && (HOST_METHODS as readonly string[]).includes(value);
}
