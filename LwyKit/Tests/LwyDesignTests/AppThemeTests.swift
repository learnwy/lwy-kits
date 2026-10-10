import Foundation
@testable import LwyDesign
import LwyTestStrings
import Testing

@Suite("主题三态与持久化（AC-21）")
struct AppThemeTests {
    init() { TestStrings.register() }

    @Test("system 不覆盖配色，light/dark 覆盖")
    func colorSchemeMapping() {
        // system must be "actively following" rather than a fixed value: mapping to nil is what avoids overriding the system appearance.
        #expect(AppTheme.system.colorScheme == nil)
        #expect(AppTheme.light.colorScheme == .light)
        #expect(AppTheme.dark.colorScheme == .dark)
    }

    @Test("存取往返")
    func roundTrip() {
        let d = UserDefaults(suiteName: "lwy.test.theme.\(UUID().uuidString)")!
        for t in AppTheme.allCases {
            ThemeStorage.save(t, to: d)
            #expect(ThemeStorage.load(d) == t)
        }
    }

    @Test("无存储时回退 system")
    func defaultsToSystem() {
        let d = UserDefaults(suiteName: "lwy.test.empty.\(UUID().uuidString)")!
        #expect(ThemeStorage.load(d) == .system)
    }

    @Test("存储值损坏时回退 system 而非崩溃")
    func corruptValueFallsBack() {
        // Real-world cases: downgrade installs, hand-edited plists, or a future enum rename.
        let d = UserDefaults(suiteName: "lwy.test.corrupt.\(UUID().uuidString)")!
        d.set("chartreuse", forKey: ThemeStorage.key)
        #expect(ThemeStorage.load(d) == .system)
    }

    @Test("每个主题都有本地化标签")
    func everyThemeHasLabel() {
        for t in AppTheme.allCases {
            let s = String(localized: t.label)
            #expect(!s.isEmpty)
            #expect(!s.hasPrefix("theme."), "the label of \(t) fell back to the key: \(s)")
        }
    }
}

@Suite("图标常量（AC-22）")
struct IconTests {
    @Test("图标名非空且不含空格")
    func namesAreWellFormed() {
        let all = [Icon.clipboard, Icon.screenshot, Icon.entities, Icon.models,
                   Icon.events, Icon.settings, Icon.connected, Icon.offline,
                   Icon.warning, Icon.menuBar]
        for n in all {
            #expect(!n.isEmpty)
            #expect(!n.contains(" "), "an SF Symbol name must not contain spaces: \(n)")
        }
    }
}
