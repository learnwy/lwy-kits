import Foundation
@testable import LwyCore
import Testing

@Suite("Settings persistence and first-run onboarding (AC-25/AC-26)")
struct AppSettingsTests {
    private func freshDefaults() -> UserDefaults {
        UserDefaults(suiteName: "lwy.test.settings.\(UUID().uuidString)")!
    }

    @Test("No save folder configured means onboarding is needed")
    func needsOnboardingWhenNoDir() {
        // This is exactly item 2 of the user's feedback: on first entry nobody asked where to save.
        #expect(AppSettings.default.needsOnboarding)
        var s = AppSettings.default
        s.captureDirBookmark = Data([1, 2, 3])
        #expect(s.needsOnboarding == false)
    }

    @Test("Save and load round trip")
    func roundTrip() {
        let d = freshDefaults()
        var s = AppSettings.default
        s.historyLimit = 1234
        s.captureCopiesToClipboard = false
        s.keepDisplayAwake = true
        SettingsStore.save(s, to: d)
        let back = SettingsStore.load(d)
        #expect(back.historyLimit == 1234)
        #expect(back.captureCopiesToClipboard == false)
        #expect(back.keepDisplayAwake)
    }

    @Test("Old settings preserve preferences and default display awake to off")
    func decodesLegacySettingsWithoutDisplayAwake() throws {
        let d = freshDefaults()
        var original = AppSettings.default
        original.captureDirBookmark = Data([1, 2, 3])
        original.captureCopiesToClipboard = false
        original.historyLimit = 1234
        original.showsDockIcon = false
        var legacy = try #require(JSONSerialization.jsonObject(
            with: JSONEncoder().encode(original)
        ) as? [String: Any])
        legacy.removeValue(forKey: "keepDisplayAwake")
        try d.set(JSONSerialization.data(withJSONObject: legacy), forKey: SettingsStore.key)

        let loaded = SettingsStore.load(d)
        #expect(loaded.captureDirBookmark == original.captureDirBookmark)
        #expect(loaded.captureCopiesToClipboard == false)
        #expect(loaded.historyLimit == 1234)
        #expect(loaded.showsDockIcon == false)
        #expect(loaded.keepDisplayAwake == false)
    }

    @Test("Nothing stored falls back to the defaults")
    func defaultsWhenEmpty() {
        #expect(SettingsStore.load(freshDefaults()) == .default)
    }

    @Test("Corrupt data falls back to the defaults instead of crashing")
    func corruptFallsBack() {
        let d = freshDefaults()
        d.set(Data("not json".utf8), forKey: SettingsStore.key)
        #expect(SettingsStore.load(d) == .default)
    }

    @Test("Out-of-range values are clamped into range — stored values are not trusted")
    func outOfRangeIsClamped() {
        // Hand-edited plists and downgrade installs can both write out-of-range values; 0ms polling would burn CPU.
        var s = AppSettings.default
        s.pollIntervalMillis = 0
        s.historyLimit = -5
        let c = s.sanitized
        #expect(c.pollIntervalMillis == AppSettings.minPollMillis)
        #expect(c.historyLimit == 10)

        s.pollIntervalMillis = 999_999
        s.historyLimit = 999_999
        let c2 = s.sanitized
        #expect(c2.pollIntervalMillis == AppSettings.maxPollMillis)
        #expect(c2.historyLimit == 10000)
    }

    @Test("Out-of-range values are clamped on save and never reach the disk")
    func saveSanitizes() {
        let d = freshDefaults()
        var s = AppSettings.default
        s.pollIntervalMillis = 1
        SettingsStore.save(s, to: d)
        #expect(SettingsStore.load(d).pollIntervalMillis == AppSettings.minPollMillis)
    }
}
