// CopyButton — copies its text through the kit's clipboard effect (the browser, then the host)
// and says what happened: the label reads the outcome for a moment, a polite status repeats it
// for assistive technology, and `onOutcome` reports it to the page.
import { useEffect, useState } from 'react';
import { type ClipboardOutcome, copyText } from '#ui/effects';
import { useI18n } from '#ui/hooks/use-i18n';
import { Button } from '#ui/components/button';
import { copyButtonMessages, type CopyButtonMessageKey } from './copy-button.strings';
import type { CopyButtonProps } from './types';

/** How long the button shows the outcome before it reads its idle label again. */
export const COPY_OUTCOME_MS = 1500;

const OUTCOME_LABEL = {
  copied: 'copyButton.copied',
  unsupported: 'copyButton.unsupported',
  denied: 'copyButton.denied',
} as const satisfies Record<ClipboardOutcome, CopyButtonMessageKey>;

export function CopyButton({
  text,
  label,
  onOutcome,
  disabled,
  variant,
  size = 'sm',
  host,
}: CopyButtonProps) {
  const { t } = useI18n(copyButtonMessages);
  const [outcome, setOutcome] = useState<ClipboardOutcome | null>(null);
  useEffect(() => {
    if (outcome === null) return;
    const timer = setTimeout(() => setOutcome(null), COPY_OUTCOME_MS);
    return () => clearTimeout(timer);
  }, [outcome]);
  const said = outcome === null ? null : t(OUTCOME_LABEL[outcome]);
  return (
    // The wrapper anchors the visually hidden status: an absolutely positioned `sr-only` element
    // would otherwise attach to the nearest positioned ancestor and can make a scrolling pane's
    // page scroll.
    <span className="relative inline-flex">
      <Button
        size={size}
        variant={variant}
        icon="copy"
        disabled={disabled}
        data-copy={outcome ?? ''}
        onClick={async () => {
          const result = await copyText(typeof text === 'function' ? text() : text, { host });
          setOutcome(result);
          onOutcome?.(result);
        }}
      >
        {said ?? label ?? t('copyButton.copy')}
      </Button>
      <span role="status" className="sr-only">
        {said}
      </span>
    </span>
  );
}
