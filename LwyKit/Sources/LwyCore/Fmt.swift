import Foundation

/// Locale-aware formatting (AC-24): the one owner of how the apps show times, sizes, and counts.
///
/// Why it exists: the clipboard history and screenshot lists are full of timestamps. A
/// hand-rolled `"yyyy-MM-dd HH:mm"` goes wrong across the board in non-Chinese locales, 12/24-hour
/// settings, and different calendars, and nobody files a bug for that; it just "feels off". A
/// relative time measured against an implicit "now" (`.formatted(.relative(...))`,
/// `Text(date, style: .relative)`) cannot be tested, so outside this file the SwiftLint rule
/// `no_relative_time_format` rejects it: callers pass the app's locale and an ``LwyClock``.
public enum Fmt {
    /// Relative time in lists, e.g. "3 minutes ago", in `locale`, measured from the injected
    /// clock's ``LwyClock/now`` (a ``FixedClock`` in tests).
    public static func relative(_ date: Date, clock: any LwyClock, locale: Locale) -> String {
        let formatter = RelativeDateTimeFormatter()
        formatter.dateTimeStyle = .named
        formatter.locale = locale
        return formatter.localizedString(for: date, relativeTo: clock.now)
    }

    /// Absolute time (details, a hover tooltip, "last checked"): date and time in `locale`'s
    /// 12/24-hour convention, shown in `timeZone` and naming it ("10:15 AM GMT+8"), so a time read
    /// beside another device's is never ambiguous.
    public static func absolute(_ date: Date, locale: Locale, timeZone: TimeZone) -> String {
        date.formatted(style(locale: locale, timeZone: timeZone).year().month(.abbreviated).day())
    }

    /// Time of day only (a status's "last checked"), with its time zone, in `locale`.
    public static func time(_ date: Date, locale: Locale, timeZone: TimeZone) -> String {
        date.formatted(style(locale: locale, timeZone: timeZone))
    }

    private static func style(locale: Locale, timeZone: TimeZone) -> Date.FormatStyle {
        Date.FormatStyle(locale: locale, calendar: locale.calendar, timeZone: timeZone)
            .hour().minute().timeZone(.localizedGMT(.short))
    }

    /// Byte count, e.g. "1.2 MB": uses the system formatter instead of dividing by 1024 by hand.
    public static func bytes(_ count: Int) -> String {
        count.formatted(.byteCount(style: .file))
    }

    /// Byte count in `locale`, e.g. "1,2 MB" in German.
    public static func bytes(_ count: Int, locale: Locale) -> String {
        count.formatted(.byteCount(style: .file).locale(locale))
    }

    /// Integers (history entry counts and so on): with the locale's thousands separator.
    public static func count(_ n: Int) -> String { n.formatted(.number) }
}
