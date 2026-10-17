import Foundation

protocol AgoFormatting {
    func localizedString(for date: Date, relativeTo reference: Date) -> String
}

/// Rejected fixture (no_relative_time_format): measuring from `.now` reads the device clock.
func ago(_ date: Date, formatter: some AgoFormatting) -> String {
    formatter.localizedString(for: date, relativeTo: .now)
}
