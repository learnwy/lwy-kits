import Foundation

public enum UtilityDateInput: String, CaseIterable, Sendable {
    case iso, seconds, milliseconds
}

/// Millisecond precision, with a strict Gregorian date and explicit timestamp units.
public struct UtilityDate: Equatable, Sendable {
    public let milliseconds: Int64
    public var date: Date { Date(timeIntervalSince1970: Double(milliseconds) / 1000) }
    public var seconds: String {
        if milliseconds % 1000 == 0 { return String(milliseconds / 1000) }
        let magnitude = abs(milliseconds)
        let fraction = String(format: "%03lld", magnitude % 1000)
            .replacingOccurrences(of: "0+$", with: "", options: .regularExpression)
        return "\(milliseconds < 0 ? "-" : "")\(magnitude / 1000).\(fraction)"
    }

    public var utc: String { formatted(timeZone: TimeZone(secondsFromGMT: 0)!, pattern: "yyyy-MM-dd'T'HH:mm:ss.SSS'Z'") }

    public func local(timeZone: TimeZone, locale: Locale) -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.gregorianStartDate = .distantPast
        formatter.locale = locale
        formatter.timeZone = timeZone
        formatter.dateStyle = .medium
        formatter.timeStyle = .long
        return formatter.string(from: date)
    }

    public static func now(_ date: Date) -> Self? { checked((date.timeIntervalSince1970 * 1000).rounded(.down)) }

    public static func parse(_ source: String, as mode: UtilityDateInput) -> Self? {
        let text = source.trimmingCharacters(in: .whitespacesAndNewlines)
        guard text.utf8.count <= 128 else { return nil }
        if mode != .iso {
            let pattern = mode == .seconds ? #"^[+-]?[0-9]+(?:\.[0-9]{1,3})?$"# : #"^[+-]?[0-9]+$"#
            guard text.range(of: pattern, options: .regularExpression) != nil,
                  let decimal = Decimal(string: text, locale: Locale(identifier: "en_US_POSIX")) else { return nil }
            let milliseconds = decimal * (mode == .seconds ? 1000 : 1)
            return checked(NSDecimalNumber(decimal: milliseconds).doubleValue)
        }
        let pattern = #"^([0-9]{4})-([0-9]{2})-([0-9]{2})(?:T([0-9]{2}):([0-9]{2})(?::([0-9]{2})(?:\.([0-9]{1,3}))?)?(Z|[+-][0-9]{2}:[0-9]{2})?)?$"#
        guard let regex = try? NSRegularExpression(pattern: pattern),
              let match = regex.firstMatch(in: text, range: NSRange(text.startIndex..., in: text)) else { return nil }
        func capture(_ index: Int) -> String? {
            Range(match.range(at: index), in: text).map { String(text[$0]) }
        }
        guard let year = capture(1).flatMap(Int.init), year >= 1,
              let month = capture(2).flatMap(Int.init), (1 ... 12).contains(month),
              let day = capture(3).flatMap(Int.init), (1 ... 31).contains(day) else { return nil }
        let hour = capture(4).flatMap(Int.init) ?? 0
        let minute = capture(5).flatMap(Int.init) ?? 0
        let second = capture(6).flatMap(Int.init) ?? 0
        guard hour < 24, minute < 60, second < 60 else { return nil }
        let fraction = capture(7) ?? "0"
        let millis = Int(fraction.padding(toLength: 3, withPad: "0", startingAt: 0)) ?? 0
        var offset = 0
        if let zone = capture(8), zone != "Z" {
            let parts = zone.dropFirst().split(separator: ":").compactMap { Int($0) }
            guard parts.count == 2, parts[0] <= 23, parts[1] < 60 else { return nil }
            offset = (parts[0] * 3600 + parts[1] * 60) * (zone.hasPrefix("-") ? -1 : 1)
        }
        // ISO uses the proleptic Gregorian calendar, including dates before the 1582 cutover.
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
        let lengths = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        guard day <= lengths[month - 1] else { return nil }
        let priorYear = year - 1
        let days = priorYear * 365 + priorYear / 4 - priorYear / 100 + priorYear / 400
            + lengths.prefix(month - 1).reduce(0, +) + day - 1 - 719_162
        let seconds = days * 86400 + hour * 3600 + minute * 60 + second - offset
        return checked(Double(seconds * 1000 + millis))
    }

    private static func checked(_ value: Double) -> Self? {
        guard value.isFinite, value >= -62_135_596_800_000, value <= 253_402_300_799_999 else { return nil }
        return Self(milliseconds: Int64(value.rounded()))
    }

    private func formatted(timeZone: TimeZone, pattern: String) -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.gregorianStartDate = .distantPast
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = timeZone
        formatter.dateFormat = pattern
        return formatter.string(from: date)
    }
}
