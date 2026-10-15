import Foundation

/// Locale-aware formatting (AC-24).
///
/// Why it exists: the clipboard history and screenshot lists are full of timestamps. A
/// hand-rolled `"yyyy-MM-dd HH:mm"` goes wrong across the board in non-Chinese locales, 12/24-hour
/// settings, and different calendars, and nobody files a bug for that; it just "feels off".
public enum Fmt {
    /// Relative time in lists, e.g. "3 minutes ago" (localized to the current locale), measured
    /// from `reference`, the caller's clock reading (``LwyClock/now``).
    public static func relative(_ date: Date, to reference: Date) -> String {
        let formatter = RelativeDateTimeFormatter()
        formatter.dateTimeStyle = .named
        return formatter.localizedString(for: date, relativeTo: reference)
    }

    /// Absolute time (details / hover tooltip): switches between 12/24-hour clocks by locale.
    public static func absolute(_ date: Date) -> String {
        date.formatted(date: .abbreviated, time: .shortened)
    }

    /// Byte count, e.g. "1.2 MB": uses the system formatter instead of dividing by 1024 by hand.
    public static func bytes(_ count: Int) -> String {
        count.formatted(.byteCount(style: .file))
    }

    /// Integers (history entry counts and so on): with the locale's thousands separator.
    public static func count(_ n: Int) -> String { n.formatted(.number) }
}
