import Testing
import Foundation
@testable import LwyCore

private func v(_ m: String, _ b: String, _ t: TimeInterval) -> InstanceVersion {
    InstanceVersion(marketing: m, build: b, builtAt: Date(timeIntervalSince1970: t))
}

@Suite("实例版本仲裁")
struct InstanceVersionTests {
    @Test("语义化版本比较，不是字符串比较")
    func semanticNotLexical() {
        // 字符串比较会说 "0.10.0" < "0.9.0"（因为 '1' < '9'），这是经典错误。
        #expect(v("0.9.0", "1", 0) < v("0.10.0", "1", 0))
        #expect(v("1.0.0", "1", 0) > v("0.99.99", "1", 0))
    }

    @Test("版本号相同时比构建号")
    func buildBreaksTie() {
        #expect(v("0.1.0", "5", 0) < v("0.1.0", "12", 0))
    }

    @Test("版本与构建号都相同时比构建时间——开发期唯一有区分度的一维")
    func mtimeBreaksTie() {
        // 迭代中版本号往往不动，只有重新构建的 mtime 在前进。
        #expect(v("0.1.0", "1", 1000) < v("0.1.0", "1", 2000))
    }

    @Test("1 秒内视为同龄，避免来回互杀")
    func toleratesClockJitter() {
        #expect((v("0.1.0", "1", 1000.0) < v("0.1.0", "1", 1000.5)) == false)
        #expect((v("0.1.0", "1", 1000.5) < v("0.1.0", "1", 1000.0)) == false)
    }

    @Test("没有其它实例时直接接管")
    func noOtherInstanceTakesOver() {
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 0), theirs: nil) == .takeOver)
    }

    /// 用户的场景：刚构建了新代码去跑，不该被几小时前的旧实例挡住。
    @Test("新版本接管旧版本")
    func newerTakesOver() {
        #expect(InstanceArbiter.decide(mine: v("0.2.0", "1", 0),
                                       theirs: v("0.1.0", "1", 0)) == .takeOver)
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 5000),
                                       theirs: v("0.1.0", "1", 1000)) == .takeOver)
    }

    @Test("旧版本让位，不去杀新的")
    func olderYields() {
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 0),
                                       theirs: v("0.2.0", "1", 0)) == .yield)
    }

    /// 同版本保留已运行的那个：双击图标不该把正在用的实例杀掉重启。
    @Test("同版本让位给已运行的实例")
    func sameVersionYieldsToRunning() {
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 1000),
                                       theirs: v("0.1.0", "1", 1000)) == .yield)
    }

    @Test("能读出本进程的版本")
    func currentIsReadable() {
        let c = InstanceVersion.current()
        #expect(!c.marketing.isEmpty)
        #expect(!c.describe.isEmpty)
    }
}
