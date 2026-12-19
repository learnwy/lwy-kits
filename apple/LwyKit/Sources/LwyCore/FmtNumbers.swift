import Foundation

/// Whether an amount uses the locale's compact units or all its digits.
public enum DisplayNumberUnit: String, Sendable, CaseIterable {
    case auto, exact
}

/// The selected display and its fully expanded, localized equivalent.
public struct FormattedAmount: Equatable, Sendable {
    public let display: String
    public let exact: String
}

public extension Fmt {
    /// Compact counts use up to three significant digits. The exact count keeps every digit.
    static func count(_ value: Int64, unit: DisplayNumberUnit, locale: Locale) -> FormattedAmount {
        let exact = value.formatted(.number.locale(locale))
        let display = unit == .auto ? compactNumber(Decimal(value), locale: locale) : nil
        return FormattedAmount(display: display ?? exact, exact: exact)
    }

    /// Reads a signed decimal with a period separator and optional exponent, then rounds half-up to cents.
    static func currencyDecimal(
        _ rawDecimal: String, code: String = "USD", unit: DisplayNumberUnit = .auto, locale: Locale
    ) -> FormattedAmount? {
        guard var value = parseDecimal(rawDecimal) else { return nil }
        var rounded = Decimal()
        NSDecimalRound(&rounded, &value, 2, .plain)

        let currency = Decimal.FormatStyle.Currency(code: code, locale: locale)
        let exact = rounded.formatted(currency.precision(.fractionLength(2)))
        guard unit == .auto, let compact = compactNumber(abs(rounded), locale: locale) else {
            return FormattedAmount(display: exact, exact: exact)
        }

        // Compact currency notation needs macOS 15 / iOS 18. Use the localized currency pattern
        // with a single integer field so its sign, symbol, spacing and bidi marks stay intact.
        var pattern = currency.precision(.fractionLength(0)).attributed.format(rounded < 0 ? -1 : 1)
        guard let digits = pattern.runs.first(where: { $0.numberPart == .integer }) else {
            return FormattedAmount(display: exact, exact: exact)
        }
        pattern.replaceSubrange(digits.range, with: AttributedString(compact))
        return FormattedAmount(display: String(pattern.characters), exact: exact)
    }

    /// Formats a fraction as a percentage, omitting trailing fractional zeros.
    static func percent(_ fraction: Double, fractionDigits: Int = 1, locale: Locale) -> String {
        fraction.formatted(.percent.locale(locale).precision(.fractionLength(0 ... max(0, fractionDigits))))
    }

    /// Shows days, hours and minutes, using seconds for durations shorter than a minute.
    static func duration(seconds: Int, locale: Locale) -> String {
        let units: Set<Duration.UnitsFormatStyle.Unit> = seconds.magnitude < 60 ? [.seconds] : [.days, .hours, .minutes]
        return Duration.seconds(seconds).formatted(.units(allowed: units, width: .abbreviated).locale(locale))
    }

    private static func compactNumber(_ value: Decimal, locale: Locale) -> String? {
        let style = Decimal.FormatStyle(locale: locale).grouping(.never)
            .precision(.significantDigits(1 ... 3)).rounded(rule: .toNearestOrAwayFromZero)
        let compact = style.notation(.compactName).format(value)
        // Below the locale's first compact unit, keep the exact grouping and precision.
        return compact == style.format(value) ? nil : compact
    }

    private static func parseDecimal(_ raw: String) -> Decimal? {
        // Decimal(string:) also accepts numeric prefixes and can truncate an oversized mantissa.
        guard let match = raw.wholeMatch(of: /[+-]?([0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?/),
              let value = Decimal(string: raw, locale: Locale(identifier: "en_US_POSIX")) else { return nil }
        let zeros = CharacterSet(charactersIn: "0")
        let digits = match.1.filter(\.isNumber).trimmingCharacters(in: zeros)
        return digits == value.significand.description.trimmingCharacters(in: zeros) ? value : nil
    }
}
