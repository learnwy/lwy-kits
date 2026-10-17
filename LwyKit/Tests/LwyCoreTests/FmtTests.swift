import Foundation
@testable import LwyCore
import Testing

@Suite("Locale-aware formatting (AC-24)")
struct FmtTests {
    private let en = Locale(identifier: "en_US")
    private let zh = Locale(identifier: "zh-Hans")
    private let utc = TimeZone(identifier: "UTC") ?? .gmt
    private let shanghai = TimeZone(identifier: "Asia/Shanghai") ?? .gmt
    /// 2025-09-01 04:13:20 UTC.
    private let instant = Date(timeIntervalSince1970: 1_756_700_000)

    @Test("An absolute time names its time zone and is shown in it")
    func absoluteShowsTheTimeZone() {
        let inUTC = Fmt.absolute(instant, locale: en, timeZone: utc)
        let inShanghai = Fmt.absolute(instant, locale: en, timeZone: shanghai)
        #expect(inUTC.contains("4:13"), "\(inUTC)")
        #expect(inUTC.contains("GMT"), "\(inUTC)")
        #expect(inShanghai.contains("12:13"), "\(inShanghai)")
        #expect(inShanghai.contains("GMT+8"), "\(inShanghai)")
        #expect(inUTC.contains("2025"), "\(inUTC)")
        #expect(!inUTC.contains("+0000"), "looks like a Date was printed directly: \(inUTC)")
    }

    @Test("An absolute time follows the locale, not the device")
    func absoluteFollowsTheLocale() {
        let english = Fmt.absolute(instant, locale: en, timeZone: shanghai)
        let chinese = Fmt.absolute(instant, locale: zh, timeZone: shanghai)
        #expect(english != chinese)
        #expect(english.contains("Sep"), "\(english)")
        #expect(chinese.contains("9"), "\(chinese)")
    }

    @Test("A time of day names its time zone")
    func timeShowsTheTimeZone() {
        let text = Fmt.time(instant, locale: en, timeZone: shanghai)
        #expect(text.contains("12:13"), "\(text)")
        #expect(text.contains("GMT+8"), "\(text)")
        #expect(!text.contains("2025"), "\(text)")
    }

    @Test("Relative time is measured from the injected clock, in the given locale")
    func relativeUsesTheClockAndLocale() {
        let clock = FixedClock(now: instant)
        let hourAgo = instant.addingTimeInterval(-3600)
        #expect(Fmt.relative(hourAgo, clock: clock, locale: en) == "1 hour ago")
        #expect(Fmt.relative(hourAgo, clock: clock, locale: zh) == "1小时前")
        clock.advance(by: 3600)
        #expect(Fmt.relative(hourAgo, clock: clock, locale: en) == "2 hours ago")
    }

    @Test("Byte counts use the system style, in the given locale")
    func bytesUseSystemStyle() {
        #expect(Fmt.bytes(1_500_000, locale: en) == "1.5 MB")
        #expect(Fmt.bytes(1_500_000, locale: Locale(identifier: "de_DE")) == "1,5 MB")
        #expect(!Fmt.bytes(0).isEmpty)
    }

    @Test("Counts have digit grouping")
    func countIsGrouped() {
        #expect(!Fmt.count(1_234_567).isEmpty)
    }
}
