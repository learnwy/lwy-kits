import Foundation

/// Window identity and dedupe rules (AC-20).
///
/// Why model this instead of scattering strings: AC-20 requires "reuse an existing window rather
/// than opening a duplicate", which is **testable behavior**. With window identity collected into
/// a value type, "should the same target be reused" can be asserted without launching any UI;
/// scattered `openWindow(id: "annotate")` calls can only be checked by clicking through by hand.
public enum WindowTarget: Hashable, Sendable, Codable {
    /// Main window. Can be opened multiple times, one per boundary, without interfering with each other.
    case main(boundary: String)
    /// Screenshot annotation window. One per screenshot, deduped by shotID.
    case annotate(shotID: String)
    /// Settings destination inside the singleton main workspace (⌘,).
    case settings

    /// The scene id of the SwiftUI `WindowGroup`/`Window`.
    public var sceneID: String {
        switch self {
        case .main: "main"
        case .annotate: "annotate"
        case .settings: "main"
        }
    }

    /// The dedupe key for `openWindow(value:)`. **The same key must reuse the same window**.
    ///
    /// Note the difference between `settings` and `annotate`: the settings window is globally
    /// unique (the key has no parameters), while annotation windows are distinguished per
    /// screenshot (the key includes shotID). Opening the same image again should focus the
    /// existing window, and different images each get their own.
    public var dedupeKey: String {
        switch self {
        case .main(let b): "main:\(b)"
        case .annotate(let s): "annotate:\(s)"
        case .settings: "settings"
        }
    }

    /// Whether this target allows several instances to exist at once.
    public var allowsMultipleInstances: Bool {
        switch self {
        case .main: true       // one per boundary
        case .annotate: true   // one per screenshot
        case .settings: false  // Settings reuses the singleton workspace.
        }
    }
}

/// Registry of open windows: `openWindow` dedupe relies on it rather than on SwiftUI guessing.
///
/// SwiftUI's `Window` is naturally a singleton, but `WindowGroup` opens a new window per value;
/// to achieve AC-20's "reuse", we need to know whether a window already exists for a value.
public final class WindowRegistry: @unchecked Sendable {
    private let lock = NSLock()
    private var open: Set<String> = []

    public init() {}

    /// Requests opening a window. Returns `true` = a new one must be opened; `false` = it already
    /// exists, so focus it instead of reopening.
    public func requestOpen(_ target: WindowTarget) -> Bool {
        lock.withLock {
            let key = target.dedupeKey
            if open.contains(key) { return false }
            open.insert(key)
            return true
        }
    }

    public func didClose(_ target: WindowTarget) {
        lock.withLock { _ = open.remove(target.dedupeKey) }
    }

    public func isOpen(_ target: WindowTarget) -> Bool {
        lock.withLock { open.contains(target.dedupeKey) }
    }

    public var count: Int { lock.withLock { open.count } }
}
