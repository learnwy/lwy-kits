import Foundation
import LwyCore
@testable import LwyDesign
import LwyI18n
import Testing

@Suite("Embedded presentation hint")
struct EmbeddedPresentationTests {
    /// The regional part of a hint whose every regional choice is `system`.
    private static let systemRegional = "region=system&tz=system&currency=system&units=system&temp=system&hour=system&week=system"

    @Test("The hint uses the web grammar and keeps the reader's fragment")
    func hintURL() {
        let file = URL(fileURLWithPath: "/tmp/Reader/index.html")
        let hint = EmbeddedPresentation(theme: .dark, palette: .aurora, language: .simplifiedChinese)
        let query = "embedded=1&mode=dark&palette=aurora&lang=zh-CN&\(Self.systemRegional)"
        #expect(hint.url(for: file).absoluteString == "file:///tmp/Reader/index.html?\(query)")
        #expect(hint.url(for: file, fragment: "/zh/02.md").absoluteString
            == "file:///tmp/Reader/index.html?\(query)#/zh/02.md")
        let system = EmbeddedPresentation(themeValue: "system", paletteValue: "future", languageValue: "en")
        #expect(system.url(for: file).query == "embedded=1&mode=system&palette=cobalt&lang=en&\(Self.systemRegional)")
        #expect(EmbeddedPresentation(themeValue: "", paletteValue: "nebula", languageValue: "zh-Hans").webLanguage == "zh-CN")
    }

    @Test("The regional choices travel under the web parameter names")
    func regionalParameters() {
        let regional = RegionalSettings(region: "JP", timeZone: "Asia/Tokyo", currency: "JPY", measurement: "us",
                                        temperature: "fahrenheit", hourCycle: "h12", weekStart: "saturday")
        let hint = EmbeddedPresentation(themeValue: "light", paletteValue: "classic", languageValue: "en", regional: regional)
        let query = hint.url(for: URL(fileURLWithPath: "/tmp/index.html")).query
        #expect(query == "embedded=1&mode=light&palette=classic&lang=en"
            + "&region=JP&tz=Asia/Tokyo&currency=JPY&units=us&temp=fahrenheit&hour=h12&week=saturday")
        #expect(EmbeddedPresentation.isHintQuery(query))
    }

    @Test("Legacy palette hints remain valid and stored names produce canonical hints")
    func legacyPaletteHints() {
        for (legacy, canonical) in [("tide", "aurora"), ("slate", "classic"), ("plum", "nebula")] {
            #expect(EmbeddedPresentation.isHintQuery("embedded=1&palette=\(legacy)"))
            let hint = EmbeddedPresentation(themeValue: "dark", paletteValue: legacy, languageValue: "en")
            #expect(hint.queryItems.contains(URLQueryItem(name: "palette", value: canonical)))
        }
    }

    @Test("Only an absent query or a well-formed hint is admitted")
    func hintQueryValidation() {
        for theme in AppTheme.allCases {
            for palette in AppPalette.allCases {
                for language in AppLanguage.allCases {
                    let hint = EmbeddedPresentation(theme: theme, palette: palette, language: language)
                    #expect(hint.queryItems.contains(URLQueryItem(name: "mode", value: theme.rawValue)))
                    #expect(hint.queryItems.contains(URLQueryItem(name: "palette", value: palette.rawValue)))
                    #expect(EmbeddedPresentation.isHintQuery(hint.url(for: URL(fileURLWithPath: "/tmp/index.html")).query))
                }
            }
        }
        // Every choice of every regional field round-trips through the hint.
        for field in RegionalField.allCases {
            for choice in field.choices {
                let name = EmbeddedPresentation.regionalParameters.first { $0.field == field }?.name ?? field.rawValue
                let regional = RegionalSettings.with(field, choice)
                #expect(regional[field] == choice)
                let url = EmbeddedPresentation(theme: .system, palette: .cobalt, language: .system, regional: regional)
                    .url(for: URL(fileURLWithPath: "/tmp/index.html"))
                let carried = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems?
                    .first { $0.name == name }?.value
                #expect(carried == choice)
                #expect(EmbeddedPresentation.isHintQuery(url.query), "\(name)=\(choice)")
            }
        }
        #expect(EmbeddedPresentation.isHintQuery(nil))
        #expect(EmbeddedPresentation.isHintQuery("embedded=1"))
        #expect(EmbeddedPresentation.isHintQuery("embedded=1&tz=UTC&units=imperial"))
        #expect(!EmbeddedPresentation.isHintQuery(""))
        #expect(!EmbeddedPresentation.isHintQuery("mode=dark"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&token=secret"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&mode=dark&mode=light"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&lang=zh-Hans"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=2&palette=aurora"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&palette=future"))
        // Regional values outside the vocabulary, and the field names instead of the parameters.
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&region=XX"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&region=cn"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&tz=Mars/Base"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&currency=XYZ"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&units=furlong"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&hour=h24"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&timeZone=UTC"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&week=monday&week=sunday"))
    }
}

private extension RegionalSettings {
    /// Every field `system` except `field`, which is `choice`.
    static func with(_ field: RegionalField, _ choice: String) -> RegionalSettings {
        func value(_ other: RegionalField) -> String { other == field ? choice : RegionalField.system }
        return RegionalSettings(region: value(.region), timeZone: value(.timeZone), currency: value(.currency),
                                measurement: value(.measurement), temperature: value(.temperature),
                                hourCycle: value(.hourCycle), weekStart: value(.weekStart))
    }
}
