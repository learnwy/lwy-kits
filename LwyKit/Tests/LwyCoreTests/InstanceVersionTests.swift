import Foundation
@testable import LwyCore
import Testing

private func v(_ m: String, _ b: String, _ t: TimeInterval) -> InstanceVersion {
    InstanceVersion(marketing: m, build: b, builtAt: Date(timeIntervalSince1970: t))
}

@Suite("实例版本仲裁")
struct InstanceVersionTests {
    @Test("语义化版本比较，不是字符串比较")
    func semanticNotLexical() {
        // String comparison would say "0.10.0" < "0.9.0" (because '1' < '9'), a classic mistake.
        #expect(v("0.9.0", "1", 0) < v("0.10.0", "1", 0))
        #expect(v("1.0.0", "1", 0) > v("0.99.99", "1", 0))
    }

    @Test("版本号相同时比构建号")
    func buildBreaksTie() {
        #expect(v("0.1.0", "5", 0) < v("0.1.0", "12", 0))
    }

    @Test("版本与构建号都相同时比构建时间——开发期唯一有区分度的一维")
    func mtimeBreaksTie() {
        // Across iterations the version number often stays put; only the rebuilt mtime advances.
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

    /// The user's scenario: just built new code and ran it; it must not be blocked by an old instance from hours ago.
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

    /// At the same version, keep the one already running: double-clicking the icon must not kill and restart the instance in use.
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
