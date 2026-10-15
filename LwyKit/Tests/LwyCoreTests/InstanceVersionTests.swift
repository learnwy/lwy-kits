import Foundation
@testable import LwyCore
import Testing

private func v(_ m: String, _ b: String, _ t: TimeInterval) -> InstanceVersion {
    InstanceVersion(marketing: m, build: b, builtAt: Date(timeIntervalSince1970: t))
}

@Suite("Instance version arbitration")
struct InstanceVersionTests {
    @Test("Versions compare semantically, not as strings")
    func semanticNotLexical() {
        // String comparison would say "0.10.0" < "0.9.0" (because '1' < '9'), a classic mistake.
        #expect(v("0.9.0", "1", 0) < v("0.10.0", "1", 0))
        #expect(v("1.0.0", "1", 0) > v("0.99.99", "1", 0))
    }

    @Test("Equal versions compare build numbers")
    func buildBreaksTie() {
        #expect(v("0.1.0", "5", 0) < v("0.1.0", "12", 0))
    }

    @Test("Equal version and build compare build time — the only distinguishing dimension during development")
    func mtimeBreaksTie() {
        // Across iterations the version number often stays put; only the rebuilt mtime advances.
        #expect(v("0.1.0", "1", 1000) < v("0.1.0", "1", 2000))
    }

    @Test("Within one second counts as the same age, so instances do not kill each other back and forth")
    func toleratesClockJitter() {
        #expect((v("0.1.0", "1", 1000.0) < v("0.1.0", "1", 1000.5)) == false)
        #expect((v("0.1.0", "1", 1000.5) < v("0.1.0", "1", 1000.0)) == false)
    }

    @Test("With no other instance, take over directly")
    func noOtherInstanceTakesOver() {
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 0), theirs: nil) == .takeOver)
    }

    /// The user's scenario: just built new code and ran it; it must not be blocked by an old instance from hours ago.
    @Test("A newer version takes over from an older one")
    func newerTakesOver() {
        #expect(InstanceArbiter.decide(mine: v("0.2.0", "1", 0),
                                       theirs: v("0.1.0", "1", 0)) == .takeOver)
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 5000),
                                       theirs: v("0.1.0", "1", 1000)) == .takeOver)
    }

    @Test("An older version yields instead of killing the newer one")
    func olderYields() {
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 0),
                                       theirs: v("0.2.0", "1", 0)) == .yield)
    }

    /// At the same version, keep the one already running: double-clicking the icon must not kill and restart the instance in use.
    @Test("At the same version, yield to the running instance")
    func sameVersionYieldsToRunning() {
        #expect(InstanceArbiter.decide(mine: v("0.1.0", "1", 1000),
                                       theirs: v("0.1.0", "1", 1000)) == .yield)
    }

    @Test("The current process's version is readable")
    func currentIsReadable() {
        let c = InstanceVersion.current()
        #expect(!c.marketing.isEmpty)
        #expect(!c.describe.isEmpty)
    }
}
