import Foundation

/// Rejected fixture (no_relative_time_format): a hand-built relative formatter bypasses Fmt and the
/// app's language.
func ago(_ date: Date, reference: Date) -> String {
    let formatter = RelativeDateTimeFormatter()
    return formatter.localizedString(for: date, relativeTo: reference)
}
