// Writing the clipboard from a page: the browser's Clipboard API first, then the page's host
// (`clipboard.write` of lwy.host.v1), which a native shell answers with the system pasteboard
// and the web app with its own document's clipboard. Each call returns what happened; none throws.
import { type Host, type HostContent, hostContentFromBlob, pageHost } from '@learnwy/host';

/** What became of a copy: on the clipboard, no way to write it here, or refused. */
export type ClipboardOutcome = 'copied' | 'unsupported' | 'denied';

export interface EffectOptions {
  /** The host to fall back to; the document's host when absent, none when `null`. */
  host?: Host | null;
}

const hostOf = (options: EffectOptions) =>
  options.host === undefined ? pageHost() : (options.host ?? undefined);

async function viaHost(
  outcome: ClipboardOutcome,
  options: EffectOptions,
  content: () => Promise<HostContent>,
): Promise<ClipboardOutcome> {
  const host = hostOf(options);
  if (!host) return outcome;
  try {
    await host.clipboard.write(await content());
    return 'copied';
  } catch {
    return 'denied';
  }
}

const browserClipboard = () =>
  typeof navigator === 'undefined' ? undefined : (navigator.clipboard ?? undefined);

/** Copies `text`. */
export async function copyText(
  text: string,
  options: EffectOptions = {},
): Promise<ClipboardOutcome> {
  const clipboard = browserClipboard();
  let outcome: ClipboardOutcome = 'unsupported';
  if (clipboard?.writeText) {
    try {
      await clipboard.writeText(text);
      return 'copied';
    } catch {
      outcome = 'denied';
    }
  }
  return viaHost(outcome, options, async () => ({ mime: 'text/plain', text }));
}

/**
 * Copies an image (PNG unless the blob says otherwise). Pass the blob as a promise while it is
 * still being encoded: WebKit keeps the user gesture only for a `ClipboardItem` created inside it.
 */
export async function copyImage(
  image: Blob | Promise<Blob>,
  options: EffectOptions = {},
): Promise<ClipboardOutcome> {
  const clipboard = browserClipboard();
  let outcome: ClipboardOutcome = 'unsupported';
  if (typeof ClipboardItem !== 'undefined' && clipboard?.write) {
    try {
      const type = image instanceof Blob && image.type ? image.type : 'image/png';
      await clipboard.write([new ClipboardItem({ [type]: Promise.resolve(image) })]);
      return 'copied';
    } catch {
      outcome = 'denied';
    }
  }
  return viaHost(outcome, options, async () => {
    const blob = await image;
    return hostContentFromBlob(blob, blob.type || 'image/png');
  });
}
