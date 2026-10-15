import Foundation
@testable import LwyCore
import Testing

@Suite("Multiple windows: identity and reuse (AC-20)")
struct WindowTargetTests {
    /// The core of AC-20: "when a feature is requested from the menu bar or a hotkey, reuse the existing window instead of opening a duplicate".
    @Test("A second request for the same target reuses the window instead of opening another")
    func secondRequestReuses() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.annotate(shotID: "s1")) == true, "the first request should open a new window")
        #expect(r.requestOpen(.annotate(shotID: "s1")) == false, "the second request should reuse it")
        #expect(r.count == 1)
    }

    @Test("Different screenshots each get their own window")
    func differentShotsGetOwnWindows() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.annotate(shotID: "s1")))
        #expect(r.requestOpen(.annotate(shotID: "s2")))
        #expect(r.count == 2)
    }

    @Test("Main windows of different boundaries do not interfere")
    func mainWindowsAreScopedByBoundary() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.main(boundary: "base")))
        #expect(r.requestOpen(.main(boundary: "self")))
        #expect(r.requestOpen(.main(boundary: "base")) == false, "the same boundary should reuse the window")
        #expect(r.count == 2)
    }

    @Test("The settings window is always a singleton")
    func settingsIsSingleton() {
        let r = WindowRegistry()
        #expect(r.requestOpen(.settings))
        #expect(r.requestOpen(.settings) == false)
        #expect(WindowTarget.settings.allowsMultipleInstances == false)
        #expect(WindowTarget.settings.sceneID == "main")
    }

    @Test("A closed window can be opened again")
    func closeThenReopen() {
        let r = WindowRegistry()
        _ = r.requestOpen(.annotate(shotID: "s1"))
        r.didClose(.annotate(shotID: "s1"))
        #expect(r.isOpen(.annotate(shotID: "s1")) == false)
        #expect(r.requestOpen(.annotate(shotID: "s1")), "it should be possible to reopen after closing")
    }

    @Test("Dedupe keys do not collide")
    func dedupeKeysDoNotCollide() {
        let keys = Set([
            WindowTarget.main(boundary: "base").dedupeKey,
            WindowTarget.main(boundary: "self").dedupeKey,
            WindowTarget.annotate(shotID: "base").dedupeKey, // same parameter as main:base, on purpose
            WindowTarget.settings.dedupeKey,
        ])
        #expect(keys.count == 4, "dedupe keys collided: \(keys)")
    }
}
