import Testing
import Foundation
@testable import LwyDesign

@Suite("主题三态与持久化（AC-21）")
struct AppThemeTests {
    @Test("system 不覆盖配色，light/dark 覆盖")
    func colorSchemeMapping() {
        // system 必须是"主动跟随"而非某个固定值——映射到 nil 才不覆盖系统外观。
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
        // 真实场景：降级安装、手改 plist、或将来枚举改名。
        let d = UserDefaults(suiteName: "lwy.test.corrupt.\(UUID().uuidString)")!
        d.set("chartreuse", forKey: ThemeStorage.key)
        #expect(ThemeStorage.load(d) == .system)
    }

    @Test("每个主题都有本地化标签")
    func everyThemeHasLabel() {
        for t in AppTheme.allCases {
            let s = String(localized: t.label)
            #expect(!s.isEmpty)
            #expect(!s.hasPrefix("theme."), "\(t) 的标签回退成了 key：\(s)")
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
            #expect(!n.contains(" "), "SF Symbol 名不应含空格：\(n)")
        }
    }
}
