import Foundation
import LwyCore

/// Control for no_relative_time_format: times go through Fmt with the app's locale and an injected
/// clock. A comment may name `.formatted(.relative(...))` or RelativeDateTimeFormatter.
struct HistoryRow {
    let createdAt: Date
    let checkedAt: Date

    func caption(clock: some LwyClock, locale: Locale, timeZone: TimeZone) -> [String] {
        [
            Fmt.relative(createdAt, clock: clock, locale: locale),
            Fmt.absolute(createdAt, locale: locale, timeZone: timeZone),
            Fmt.time(checkedAt, locale: locale, timeZone: timeZone),
            "style: .relative is only text here",
        ]
    }
}
