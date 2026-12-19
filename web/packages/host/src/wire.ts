/** Wire messages shared by the client and server halves; internal to this package. */

import type { HostCancel, HostEventMessage, HostReply, HostRequest } from './host-wire.generated';
import { HOST_METHODS, HOST_PROTOCOL, type HostMethod } from './types';

// The generated messages type `lwyHost` and `kind` as plain fields; these narrow them to the
// literal each message carries so the union below discriminates on `kind`.
export interface RequestMessage extends HostRequest {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'request';
}
export interface ReplyMessage extends HostReply {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'reply';
}
export interface EventMessage extends HostEventMessage {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'event';
}
export interface CancelMessage extends HostCancel {
  lwyHost: typeof HOST_PROTOCOL;
  kind: 'cancel';
}
export type WireMessage = RequestMessage | ReplyMessage | EventMessage | CancelMessage;

export function isCallId(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0;
}
export function isCallKey(value: unknown): value is string {
  return typeof value === 'string' && /^[\x21-\x7e]{1,80}$/.test(value);
}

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
