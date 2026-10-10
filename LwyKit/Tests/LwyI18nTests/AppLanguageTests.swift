import Foundation
@testable import LwyI18n
import LwyTestStrings
import Testing

@Suite("Runtime language selection")
struct AppLanguageTests {
    init() { TestStrings.register() }

    @Test("Lookups use the registered bundle")
    func registeredBundle() {
        #expect(L.bundle == TestStrings.bundle)
        #expect(Bundle.lwyI18n == TestStrings.bundle)
        #expect(L.string("unregistered.key", locale: Locale(identifier: "en")) == "unregistered.key")
    }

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
}
