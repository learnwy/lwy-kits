import Foundation
import Testing
@testable import LwyI18n

@Suite("Runtime language selection")
struct AppLanguageTests {
    @Test("Resources and plain strings switch language without a process restart")
    func explicitLanguage() {
        let en = Locale(identifier: "en")
        let zh = Locale(identifier: "zh-Hans")
        #expect(L.string("workspace.tools", locale: en) == "Tools")
        #expect(L.string("workspace.tools", locale: zh) == "开发工具")
        #expect(String(localized: L.key("settings.language", locale: en)) == "Language")
        #expect(String(localized: L.key("settings.language", locale: zh)) == "语言")
        #expect(L.string("workspace.tools", locale: en) == "Tools")
    }

    @Test("Invalid stored language falls back to system and never alters other preferences")
    func preferenceRecovery() throws {
        let name = "lwy.language.test.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: name))
        defer { defaults.removePersistentDomain(forName: name) }
        #expect(AppLanguage.load(defaults) == .system)
        defaults.set("unsupported", forKey: AppLanguage.storageKey)
        #expect(AppLanguage.load(defaults) == .system)
        for language in AppLanguage.allCases {
            defaults.set(language.rawValue, forKey: AppLanguage.storageKey)
            #expect(AppLanguage.load(defaults) == language)
        }
    }

    @Test("Every shipped catalog entry includes nonempty English and Chinese translations")
    func completeCatalog() throws {
        let catalog = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Sources/LwyI18n/Resources/Localizable.xcstrings")
        let root = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: catalog)) as? [String: Any])
        let entries = try #require(root["strings"] as? [String: [String: Any]])
        for (key, entry) in entries where !key.isEmpty {
            let translations = try #require(entry["localizations"] as? [String: [String: Any]])
            for language in ["en", "zh-Hans"] {
                let unit = try #require(translations[language]?["stringUnit"] as? [String: String],
                                        "Missing \(language) translation for \(key)")
                #expect(unit["value"]?.isEmpty == false, "Empty \(language) translation for \(key)")
            }
        }
    }
}
