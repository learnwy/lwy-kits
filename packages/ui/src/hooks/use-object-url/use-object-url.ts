import { useEffect, useState } from 'react';

/**
 * A `blob:` URL for `blob` (an image to preview, SVG markup as an `<img>` source), or `null`
 * while there is none. The URL is made after render and revoked when `blob` changes or the
 * component unmounts, so a page that previews many files never leaks one. Pass the same `Blob`
 * object across renders (keep it in state or a memo): a new object makes a new URL.
 */
export function useObjectUrl(blob: Blob | null | undefined): string | null {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    if (!blob) {
      setUrl(null);
      return;
    }
    const next = URL.createObjectURL(blob);
    setUrl(next);
    return () => URL.revokeObjectURL(next);
  }, [blob]);
  return url;
}
