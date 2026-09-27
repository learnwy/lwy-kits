import Testing
import Foundation
@testable import LwyCore

@Suite("设置持久化与首次引导（AC-25/AC-26）")
struct AppSettingsTests {
    private func freshDefaults() -> UserDefaults {
        UserDefaults(suiteName: "lwy.test.settings.\(UUID().uuidString)")!
    }

    @Test("未配保存目录 = 需要引导")
    func needsOnboardingWhenNoDir() {
        // 这正是用户反馈的第 2 条：首次进去没人问过保存到哪。
        #expect(AppSettings.default.needsOnboarding)
        var s = AppSettings.default
        s.captureDirBookmark = Data([1, 2, 3])
        #expect(s.needsOnboarding == false)
    }

    @Test("存取往返")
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

    @Test("旧设置缺少常亮字段时保留其余偏好，并默认关闭常亮")
    func decodesLegacySettingsWithoutDisplayAwake() throws {
        let d = freshDefaults()
        var original = AppSettings.default
        original.captureDirBookmark = Data([1, 2, 3])
        original.captureCopiesToClipboard = false
        original.historyLimit = 1234
        original.showsDockIcon = false
        original.keepDisplayAwake = true
        let encoded = try JSONEncoder().encode(original)
        var legacy = try #require(JSONSerialization.jsonObject(with: encoded) as? [String: Any])
        legacy.removeValue(forKey: "keepDisplayAwake")
        d.set(try JSONSerialization.data(withJSONObject: legacy), forKey: SettingsStore.key)

        let loaded = SettingsStore.load(d)
        #expect(loaded.captureDirBookmark == original.captureDirBookmark)
        #expect(loaded.captureCopiesToClipboard == false)
        #expect(loaded.historyLimit == 1234)
        #expect(loaded.showsDockIcon == false)
        #expect(loaded.keepDisplayAwake == false)
    }

    @Test("无存储时回退默认")
    func defaultsWhenEmpty() {
        #expect(SettingsStore.load(freshDefaults()) == .default)
    }

    @Test("损坏数据回退默认而非崩溃")
    func corruptFallsBack() {
        let d = freshDefaults()
        d.set(Data("not json".utf8), forKey: SettingsStore.key)
        #expect(SettingsStore.load(d) == .default)
    }

    @Test("越界值被夹回合法区间——不信任存储值")
    func outOfRangeIsClamped() {
        // 手改 plist、降级安装都可能写进越界值；0ms 轮询会烧 CPU。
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
        #expect(c2.historyLimit == 10_000)
    }

    @Test("越界值在存盘时就被夹住，不污染磁盘")
    func saveSanitizes() {
        let d = freshDefaults()
        var s = AppSettings.default
        s.pollIntervalMillis = 1
        SettingsStore.save(s, to: d)
        #expect(SettingsStore.load(d).pollIntervalMillis == AppSettings.minPollMillis)
    }
}
