import Foundation
import LwyCore
import Testing

@Suite("Localized numeric formatting")
struct FmtNumbersTests {
    private let en = Locale(identifier: "en_US")
    private let zh = Locale(identifier: "zh_Hans")

    @Test("A count uses the locale's compact unit and keeps the complete integer")
    func compactCount() {
        let value: Int64 = 55_123_456_789
        let english = Fmt.count(value, unit: .auto, locale: en)
        let chinese = Fmt.count(value, unit: .auto, locale: zh)
        #expect(english.display == "55.1B")
        #expect(chinese.display == "551\u{4EBF}")
        #expect(english.exact == "55,123,456,789")
        #expect(chinese.exact == english.exact)
        #expect(Fmt.count(-value, unit: .auto, locale: zh).display == "-551\u{4EBF}")
    }

    @Test("The first compact unit depends on the locale")
    func countThresholds() {
        #expect(Fmt.count(0, unit: .auto, locale: en).display == "0")
        #expect(Fmt.count(999, unit: .auto, locale: en).display == "999")
        #expect(Fmt.count(1234, unit: .auto, locale: en).display == "1.23K")
        #expect(Fmt.count(1234, unit: .auto, locale: zh).display == "1,234")
        #expect(Fmt.count(10000, unit: .auto, locale: zh).display == "1\u{4E07}")
    }

    @Test("Exact counts preserve the full signed integer range")
    func exactCount() {
        for locale in [en, zh] {
            let lowest = Fmt.count(.min, unit: .exact, locale: locale)
            let highest = Fmt.count(.max, unit: .auto, locale: locale)
            #expect(lowest.display == "-9,223,372,036,854,775,808")
            #expect(lowest.exact == lowest.display)
            #expect(highest.exact == "9,223,372,036,854,775,807")
        }
    }

    @Test("USD uses localized currency symbols and compact units")
    func compactCurrency() throws {
        let raw = "20446.457195424996"
        let english = try #require(Fmt.currencyDecimal(raw, locale: en))
        let chinese = try #require(Fmt.currencyDecimal(raw, locale: zh))
        #expect(english.display == "$20.4K")
        #expect(english.exact == "$20,446.46")
        #expect(chinese.display == "US$2.04\u{4E07}")
        #expect(chinese.exact == "US$20,446.46")
        let expanded = try #require(Fmt.currencyDecimal(raw, unit: .exact, locale: zh))
        #expect(expanded.display == chinese.exact)
        #expect(expanded.exact == chinese.exact)
    }

    @Test("Currency keeps cents below a compact unit and rounds ties away from zero")
    func currencyRounding() {
        #expect(Fmt.currencyDecimal("0", locale: zh)?.display == "US$0.00")
        #expect(Fmt.currencyDecimal("1234.125", locale: zh)?.display == "US$1,234.13")
        #expect(Fmt.currencyDecimal("-1.125", locale: en)?.display == "-$1.13")
        #expect(Fmt.currencyDecimal(".004999999999999999999", locale: en)?.exact == "$0.00")
        #expect(Fmt.currencyDecimal("+125e-3", locale: en)?.exact == "$0.13")
        #expect(Fmt.currencyDecimal("9007199254740993.125", locale: en)?.exact == "$9,007,199,254,740,993.13")
    }

    @Test("A compact currency keeps a trailing symbol and its negative sign")
    func trailingCurrencySymbol() throws {
        let french = Locale(identifier: "fr_FR")
        let euros = try #require(Fmt.currencyDecimal("-20446.457", code: "EUR", locale: french))
        #expect(euros.display.hasPrefix("-20,4"))
        #expect(euros.display.hasSuffix("€"))
        #expect(euros.exact.hasSuffix("446,46\u{A0}€"))
    }

    @Test("A malformed or unrepresentable decimal has no amount", arguments: [
        "", " ", ".", "-", "USD12", "12USD", "1.2.3", "1,234", "1e", "1e+", "NaN", "inf", "12\n",
        "1e999", "123456789012345678901234567890123456789123456789",
    ])
    func invalidCurrency(raw: String) {
        #expect(Fmt.currencyDecimal(raw, locale: en) == nil)
        #expect(Fmt.currencyDecimal(raw, locale: zh) == nil)
    }

    @Test("Percent scales the fraction and the digit limit omits trailing zeros")
    func percent() {
        for locale in [en, zh] {
            #expect(Fmt.percent(0.994, locale: locale) == "99.4%")
            #expect(Fmt.percent(0, locale: locale) == "0%")
            #expect(Fmt.percent(1, locale: locale) == "100%")
            #expect(Fmt.percent(0.994, fractionDigits: 0, locale: locale) == "99%")
            #expect(Fmt.percent(0.9942, fractionDigits: 2, locale: locale) == "99.42%")
        }
        #expect(Fmt.percent(0.994, locale: Locale(identifier: "de_DE")).contains("99,4"))
    }

    @Test("Durations use localized units and omit empty components")
    func duration() {
        #expect(Fmt.duration(seconds: 90120, locale: en) == "1 day, 1 hr, 2 min")
        #expect(Fmt.duration(seconds: 90120, locale: zh) == "1\u{5929}1\u{5C0F}\u{65F6}2\u{5206}\u{949F}")
        #expect(Fmt.duration(seconds: 3600, locale: en) == "1 hr")
        #expect(Fmt.duration(seconds: 60, locale: zh) == "1\u{5206}\u{949F}")
        #expect(Fmt.duration(seconds: 12, locale: en) == "12 sec")
    }
}
