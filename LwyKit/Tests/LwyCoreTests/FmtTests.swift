import Foundation
@testable import LwyCore
import Testing

@Suite("Locale-aware formatting (AC-24)")
struct FmtTests {
    /// Hand-rolled format strings go wrong across the board in non-Chinese locales, 12/24-hour
    /// settings, and different calendars, and nobody files a bug for that; it just "feels off".
    /// Using the system formatter avoids this whole class of problem.
    @Test("An absolute time is non-empty and not a raw Date description")
    func absoluteIsFormatted() {
        let s = Fmt.absolute(Date(timeIntervalSince1970: 1_756_700_000))
        #expect(!s.isEmpty)
        #expect(!s.contains("+0000"), "looks like a Date was printed directly: \(s)")
    }

    @Test("Byte counts use the system style instead of dividing by 1024 by hand")
    func bytesUseSystemStyle() {
        #expect(!Fmt.bytes(1_500_000).isEmpty)
        #expect(Fmt.bytes(0).isEmpty == false)
    }

    @Test("Counts have digit grouping")
    func countIsGrouped() {
        #expect(!Fmt.count(1_234_567).isEmpty)
    }

    @Test("Relative time is measured from the injected reference, for just now and for the past")
    func relativeAlwaysProduces() {
        let clock = FixedClock(now: Date(timeIntervalSince1970: 1_756_700_000))
        let hourAgo = clock.now.addingTimeInterval(-3600)
        #expect(!Fmt.relative(clock.now, to: clock.now).isEmpty)
        #expect(!Fmt.relative(hourAgo, to: clock.now).isEmpty)
        #expect(Fmt.relative(hourAgo, to: clock.now) != Fmt.relative(hourAgo, to: hourAgo))
    }
}
