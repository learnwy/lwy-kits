// Bytes as text and back: standard base64 (RFC 4648 §4), URL-safe base64url (§5) with or without
// padding, and hex. A decoder returns `undefined` for text that is not in its encoding, so the
// caller words the refusal; no decoder clamps or skips a bad character.

/** Bytes per `String.fromCharCode` call: a large image must not overflow the argument list. */
const CHUNK = 0x8000;

function binaryOf(bytes: Uint8Array): string {
  let binary = '';
  for (let index = 0; index < bytes.length; index += CHUNK)
    binary += String.fromCharCode(...bytes.subarray(index, index + CHUNK));
  return binary;
}

function bytesOfBinary(binary: string): Uint8Array<ArrayBuffer> {
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes;
}

/** Bytes as standard, padded base64. */
export function base64FromBytes(bytes: Uint8Array): string {
  return btoa(binaryOf(bytes));
}

const STANDARD = /^[A-Za-z0-9+/]*={0,2}$/;
const URL_SAFE = /^[A-Za-z0-9_-]*={0,2}$/;

/** Decodes unpadded or padded base64 in the standard alphabet; `undefined` when it is not. */
function decodeStandard(text: string): Uint8Array<ArrayBuffer> | undefined {
  const unpadded = text.replace(/=+$/, '');
  // One leftover character carries 6 bits, less than a byte: no encoder writes it.
  if (unpadded.length % 4 === 1) return undefined;
  if (text.length !== unpadded.length && text.length % 4 !== 0) return undefined;
  try {
    return bytesOfBinary(atob(unpadded.padEnd(Math.ceil(unpadded.length / 4) * 4, '=')));
  } catch {
    return undefined;
  }
}

/**
 * Standard base64 as bytes, ignoring ASCII whitespace (line-wrapped MIME text decodes). Padding
 * may be left off; where present it must complete the last group. `undefined` for any other text.
 */
export function bytesFromBase64(text: string): Uint8Array<ArrayBuffer> | undefined {
  const compact = text.replace(/[\t\n\f\r ]/g, '');
  return STANDARD.test(compact) ? decodeStandard(compact) : undefined;
}

export interface Base64UrlOptions {
  /** Default `false`: JWTs, PKCE, and most URL uses leave the `=` off. */
  padding?: boolean;
}

/** Bytes as URL-safe base64url (`-` and `_`), unpadded unless `padding` asks for it. */
export function base64UrlFromBytes(
  bytes: Uint8Array,
  { padding = false }: Base64UrlOptions = {},
): string {
  const url = base64FromBytes(bytes).replace(/\+/g, '-').replace(/\//g, '_');
  return padding ? url : url.replace(/=+$/, '');
}

/** base64url, padded or not, as bytes; `undefined` for any other text (`+` and `/` included). */
export function bytesFromBase64Url(text: string): Uint8Array<ArrayBuffer> | undefined {
  if (!URL_SAFE.test(text)) return undefined;
  return decodeStandard(text.replace(/-/g, '+').replace(/_/g, '/'));
}

/** How hex digits are written. */
export type HexCase = 'lower' | 'upper';

export interface HexOptions {
  /** Default `lower`. */
  case?: HexCase;
  /** Written between bytes, such as `:` for a fingerprint or ` ` for a dump. Default none. */
  separator?: string;
}

/** Bytes as hex, two digits per byte: `hexFromBytes(b, { case: 'upper', separator: ':' })`. */
export function hexFromBytes(
  bytes: Uint8Array,
  { case: letterCase = 'lower', separator = '' }: HexOptions = {},
): string {
  const text = Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join(separator);
  return letterCase === 'upper' ? text.toUpperCase() : text;
}

/**
 * Hex as bytes, two digits per byte in either case. ASCII whitespace and a leading `0x` are
 * ignored; `undefined` for an odd digit count or any other character.
 */
export function bytesFromHex(text: string): Uint8Array<ArrayBuffer> | undefined {
  const digits = text.replace(/\s/g, '').replace(/^0x/i, '');
  if (digits.length % 2 !== 0 || !/^[0-9a-f]*$/i.test(digits)) return undefined;
  const bytes = new Uint8Array(digits.length / 2);
  for (let index = 0; index < bytes.length; index += 1)
    bytes[index] = Number.parseInt(digits.slice(index * 2, index * 2 + 2), 16);
  return bytes;
}
