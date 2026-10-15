import Foundation
@testable import LwyDesign
import LwyTestStrings
import Testing

@Suite("Three theme states and persistence (AC-21)")
struct AppThemeTests {
    init() { TestStrings.register() }

    @Test("system does not override the color scheme; light and dark do")
    func colorSchemeMapping() {
        // system must be "actively following" rather than a fixed value: mapping to nil is what avoids overriding the system appearance.
        #expect(AppTheme.system.colorScheme == nil)
        #expect(AppTheme.light.colorScheme == .light)
        #expect(AppTheme.dark.colorScheme == .dark)
    }

    @Test("Save and load round trip")
    func roundTrip() {
        let d = UserDefaults(suiteName: "lwy.test.theme.\(UUID().uuidString)")!
        for t in AppTheme.allCases {
            ThemeStorage.save(t, to: d)
            #expect(ThemeStorage.load(d) == t)
        }
    }

    @Test("Nothing stored falls back to system")
    func defaultsToSystem() {
        let d = UserDefaults(suiteName: "lwy.test.empty.\(UUID().uuidString)")!
        #expect(ThemeStorage.load(d) == .system)
    }

    @Test("A corrupt stored value falls back to system instead of crashing")
    func corruptValueFallsBack() {
        // Real-world cases: downgrade installs, hand-edited plists, or a future enum rename.
        let d = UserDefaults(suiteName: "lwy.test.corrupt.\(UUID().uuidString)")!
        d.set("chartreuse", forKey: ThemeStorage.key)
        #expect(ThemeStorage.load(d) == .system)
    }

    @Test("Every theme has a localized label")
    func everyThemeHasLabel() {
        for t in AppTheme.allCases {
            let s = String(localized: t.label)
            #expect(!s.isEmpty)
            #expect(!s.hasPrefix("theme."), "the label of \(t) fell back to the key: \(s)")
        }
    }
}

@Suite("Icon constants (AC-22)")
struct IconTests {
    @Test("Icon names are non-empty and contain no spaces")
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
