import Foundation
import Testing
import LwyI18n
@testable import LwyDesign

@Suite("Embedded presentation hint")
struct EmbeddedPresentationTests {
    @Test("The hint uses the web grammar and keeps the reader's fragment")
    func hintURL() throws {
        let file = URL(fileURLWithPath: "/tmp/Reader/index.html")
        let hint = EmbeddedPresentation(theme: .dark, palette: .tide, language: .simplifiedChinese)
        #expect(hint.url(for: file).absoluteString == "file:///tmp/Reader/index.html?embedded=1&mode=dark&palette=tide&lang=zh-CN")
        #expect(hint.url(for: file, fragment: "/zh/02.md").absoluteString
                == "file:///tmp/Reader/index.html?embedded=1&mode=dark&palette=tide&lang=zh-CN#/zh/02.md")
        let system = EmbeddedPresentation(themeValue: "system", paletteValue: "future", languageValue: "en")
        #expect(system.url(for: file).query == "embedded=1&mode=system&palette=cobalt&lang=en")
        #expect(EmbeddedPresentation(themeValue: "", paletteValue: "plum", languageValue: "zh-Hans").webLanguage == "zh-CN")
    }

    @Test("Only an absent query or a well-formed hint is admitted")
    func hintQueryValidation() {
        for theme in AppTheme.allCases {
            for palette in AppPalette.allCases {
                for language in AppLanguage.allCases {
                    let query = EmbeddedPresentation(theme: theme, palette: palette, language: language)
                        .url(for: URL(fileURLWithPath: "/tmp/index.html")).query
                    #expect(EmbeddedPresentation.isHintQuery(query))
                }
            }
        }
        #expect(EmbeddedPresentation.isHintQuery(nil))
        #expect(EmbeddedPresentation.isHintQuery("embedded=1"))
        #expect(!EmbeddedPresentation.isHintQuery(""))
        #expect(!EmbeddedPresentation.isHintQuery("mode=dark"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&token=secret"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&mode=dark&mode=light"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=1&lang=zh-Hans"))
        #expect(!EmbeddedPresentation.isHintQuery("embedded=2&palette=tide"))
    }
}
