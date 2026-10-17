import Foundation

/// Rejected fixture (no_relative_time_format): a relative format style measures from an implicit
/// "now" that a test cannot fix.
func ago(_ date: Date, locale: Locale) -> String {
    date.formatted(.relative(presentation: .named).locale(locale))
}
