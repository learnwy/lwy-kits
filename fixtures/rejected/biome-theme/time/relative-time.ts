// Rejected fixture: a page-owned relative-time formatter (the no-raw-relative-time plugin); use
// rejects: plugin no-raw-relative-time
// @learnwy/ui's `formatRelative`.
export function ago(minutes: number, locale: string): string {
  return new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(-minutes, 'minute');
}
