// RelativeTime — "3 minutes ago" from the kit clock and the page language, inside a `<time>`
// whose `dateTime` is the machine-readable instant and whose title is the absolute time with its
// zone, so the exact moment is one hover away.
import { useClock } from '../../hooks/use-clock';
import { useLocale } from '../../hooks/use-i18n';
import { formatInstant, formatRelative, instantMs } from '../../time';
import type { RelativeTimeProps } from './types';

export function RelativeTime({ value, zone, className }: RelativeTimeProps) {
  const locale = useLocale();
  const now = useClock().now();
  const at = instantMs(value);
  if (!Number.isFinite(at)) {
    // Nothing to compute from: show what was given rather than a blank.
    return <span className={className}>{String(value)}</span>;
  }
  return (
    <time
      dateTime={new Date(at).toISOString()}
      title={formatInstant(at, locale, { zone })}
      className={className}
    >
      {formatRelative(at, now, locale)}
    </time>
  );
}
