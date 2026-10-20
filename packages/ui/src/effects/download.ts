// Offering a file from a page. A browser takes it through a download link; a native shell's web
// view ignores those, so there the page's host saves it (`download` of lwy.host.v1, a save panel
// or share sheet). Each call returns what happened; none throws.
import { checkDownloadName, hasNativeHost, hostContentFromBlob, pageHost } from '@learnwy/host';
import type { EffectOptions } from './clipboard';

/**
 * What became of a download: `saved` (the host confirmed it), `offered` (the browser started a
 * download; whether the person kept it is unknown), `cancelled` (dismissed in the host's panel),
 * or `failed`.
 */
export type DownloadOutcome = 'saved' | 'offered' | 'cancelled' | 'failed';

/** How long a download's object URL stays valid; the browser has taken the file by then. */
export const DOWNLOAD_URL_LIFETIME_MS = 60_000;

function offerInBrowser(blob: Blob, name: string): DownloadOutcome {
  if (typeof document === 'undefined' || typeof URL.createObjectURL !== 'function') return 'failed';
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), DOWNLOAD_URL_LIFETIME_MS);
  return 'offered';
}

/**
 * Offers `blob` as a file named `name`. Under a native host (or when `options.host` is given)
 * the host saves it; otherwise the browser downloads it.
 */
export async function downloadBlob(
  blob: Blob,
  name: string,
  options: EffectOptions = {},
): Promise<DownloadOutcome> {
  try {
    checkDownloadName(name);
  } catch {
    return 'failed';
  }
  const host =
    options.host === undefined ? (hasNativeHost() ? pageHost() : undefined) : options.host;
  if (!host) return offerInBrowser(blob, name);
  try {
    return await host.download(name, await hostContentFromBlob(blob));
  } catch {
    return 'failed';
  }
}

/** Offers `text` as a file named `name` of media type `type` (UTF-8). */
export function downloadText(
  text: string,
  name: string,
  type = 'text/plain',
  options: EffectOptions = {},
): Promise<DownloadOutcome> {
  return downloadBlob(new Blob([text], { type: `${type};charset=utf-8` }), name, options);
}
