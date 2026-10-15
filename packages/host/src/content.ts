import type { HostContent } from './host-wire.generated';
import { HOST_CONTENT_MAX_BYTES } from './types';

/** Bytes as standard base64. */
export function base64FromBytes(bytes: Uint8Array): string {
  let binary = '';
  // Chunked so a large image does not overflow the argument list.
  for (let index = 0; index < bytes.length; index += 0x8000)
    binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
  return btoa(binary);
}

/** Standard base64 as bytes; throws on text that is not base64. */
export function bytesFromBase64(text: string): Uint8Array<ArrayBuffer> {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes;
}

/** A blob as {@link HostContent}: text for a `text/*` or JSON type, base64 otherwise. */
export async function hostContentFromBlob(blob: Blob, mime = blob.type): Promise<HostContent> {
  const type = mime || 'application/octet-stream';
  const textual = type.startsWith('text/') || /[+/]json\b/.test(type);
  return textual
    ? { mime: type, text: await blob.text() }
    : { mime: type, base64: base64FromBytes(new Uint8Array(await blob.arrayBuffer())) };
}

/** The decoded size of `content` in bytes (UTF-8 for text). */
export function hostContentSize(content: HostContent): number {
  if (content.text !== undefined) return new TextEncoder().encode(content.text).length;
  const base64 = content.base64 ?? '';
  const padding = base64.endsWith('==') ? 2 : base64.endsWith('=') ? 1 : 0;
  return Math.floor((base64.length * 3) / 4) - padding;
}

/**
 * Checks a page's argument against the contract: a media type, exactly one of `text` or
 * `base64`, at most {@link HOST_CONTENT_MAX_BYTES}. Throws a fixed message otherwise.
 */
export function checkHostContent(value: unknown): HostContent {
  if (typeof value !== 'object' || value === null) throw new Error('content must be an object');
  const { mime, text, base64 } = value as Record<string, unknown>;
  if (typeof mime !== 'string' || !mime.includes('/'))
    throw new Error('content mime must be a media type');
  const hasText = typeof text === 'string';
  const hasBase64 = typeof base64 === 'string';
  if (
    hasText === hasBase64 ||
    (text !== undefined && !hasText) ||
    (base64 !== undefined && !hasBase64)
  )
    throw new Error('content must carry exactly one of text or base64');
  const content: HostContent = hasText
    ? { mime, text: text as string }
    : { mime, base64: base64 as string };
  if (hostContentSize(content) > HOST_CONTENT_MAX_BYTES) throw new Error('content is too large');
  return content;
}

/** Checks a download name: non-empty, at most 255 characters, no path separator. */
export function checkDownloadName(value: unknown): string {
  if (typeof value !== 'string') throw new Error('name must be a string');
  const name = value.trim();
  if (!name || name.length > 255 || /[/\\]/.test(name) || name === '.' || name === '..')
    throw new Error('name must be a plain file name');
  return name;
}
