import Foundation
@testable import LwyI18n
import LwyTestStrings
import Testing

/// lwy-i18n renders a plural block as an xcstrings `substitutions` plural variation, and the
/// generated Swift accessor formats it as `String(format: L.string(key, locale:), locale:, ...)`.
/// The plural form survives only because the string `L.string` returns still carries the compiled
/// plural rule into `String(format:)`; these cases fail if the kit's lookup ever flattens it to
/// the bare `%#@n@` format.
@Suite("Plural variations survive the kit's formatting path")
struct PluralFormatTests {
    init() { TestStrings.register() }

    /// The generated accessor of `test.files` (`{n, plural, one {# file} other {# files}} in {dir}`),
    /// spelled exactly as lwy-i18n's `render_swift` writes it.
    private func testFiles(_ n: Int, _ dir: String, locale: Locale) -> String {
        String(format: L.string("test.files", locale: locale), locale: locale, n, dir)
    }

    @Test("English picks the one form for 1 and the other form for many")
    func english() {
        let en = Locale(identifier: "en")
        #expect(testFiles(1, "docs", locale: en) == "1 file in docs")
        #expect(testFiles(5, "docs", locale: en) == "5 files in docs")
        #expect(testFiles(0, "docs", locale: en) == "0 files in docs")
    }

    @Test("Control: the same format as a plain string loses the plural rule")
    func plainFormatLosesThePlural() {
        let en = Locale(identifier: "en")
        let plain = ["%1$#@n@", "in", "%2$@"].joined(separator: " ")
        #expect(String(format: plain, locale: en, 1, "docs") != "1 file in docs")
    }

    @Test("Simplified Chinese has only the other form, so 1 and many both use it")
    func simplifiedChinese() {
        let zh = Locale(identifier: "zh-Hans")
        #expect(testFiles(1, "docs", locale: zh) == "docs 中 1 个文件")
        #expect(testFiles(5, "docs", locale: zh) == "docs 中 5 个文件")
    }
}
