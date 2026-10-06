import Testing
import Foundation
@testable import LwyCore

@Suite("多窗口：身份与复用（AC-20）")
struct WindowTargetTests {
    /// AC-20 的核心："从菜单栏或快捷键请求某功能时，复用已存在的窗口而非重复开窗"。
    @Test("同一目标第二次请求应复用，不新开")
    func secondRequestReuses() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.annotate(shotID: "s1")) == true, "首次应新开")
        #expect(r.requestOpen(.annotate(shotID: "s1")) == false, "第二次应复用")
        #expect(r.count == 1)
    }

    @Test("不同截图各开各的窗")
    func differentShotsGetOwnWindows() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.annotate(shotID: "s1")))
        #expect(r.requestOpen(.annotate(shotID: "s2")))
        #expect(r.count == 2)
    }

    @Test("不同 boundary 的主窗互不干扰")
    func mainWindowsAreScopedByBoundary() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.main(boundary: "base")))
        #expect(r.requestOpen(.main(boundary: "self")))
        #expect(r.requestOpen(.main(boundary: "base")) == false, "同 boundary 应复用")
        #expect(r.count == 2)
    }

    @Test("设置窗恒单例")
    func settingsIsSingleton() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.settings))
        #expect(r.requestOpen(.settings) == false)
        #expect(WindowTarget.settings.allowsMultipleInstances == false)
        #expect(WindowTarget.settings.sceneID == "main")
    }

    @Test("关闭后可再次打开")
    func closeThenReopen() {
        let r = WindowRegistry()
        _ = r.requestOpen(.annotate(shotID: "s1"))
        r.didClose(.annotate(shotID: "s1"))
        #expect(r.isOpen(.annotate(shotID: "s1")) == false)
        #expect(r.requestOpen(.annotate(shotID: "s1")), "关闭后应能重新打开")
    }

    @Test("去重键不串台")
    func dedupeKeysDoNotCollide() {
        let keys = Set([
            WindowTarget.main(boundary: "base").dedupeKey,
            WindowTarget.main(boundary: "self").dedupeKey,
            WindowTarget.annotate(shotID: "base").dedupeKey,  // 与 main:base 同名参数，故意
            WindowTarget.settings.dedupeKey,
        ])
        #expect(keys.count == 4, "去重键发生碰撞：\(keys)")
    }
}
