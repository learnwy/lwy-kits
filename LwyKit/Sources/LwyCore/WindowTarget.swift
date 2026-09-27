import Foundation

/// 窗口标识与去重规则（AC-20）。
///
/// 为什么要建模而不是散落字符串：AC-20 要求"复用已存在的窗口而非重复开窗"，
/// 这是**可测行为**。把窗口身份收成值类型后，"同一目标是否该复用"可以在
/// 不启动 UI 的前提下断言；散落的 `openWindow(id: "annotate")` 只能靠人肉点。
public enum WindowTarget: Hashable, Sendable, Codable {
    /// 主窗口。可多开——不同 boundary 各一个，互不干扰。
    case main(boundary: String)
    /// 截图标注窗。每张截图一个，按 shotID 去重。
    case annotate(shotID: String)
    /// Legacy settings-window identity retained for Codable compatibility.
    /// The Mac app now selects Settings in its main window instead of opening this scene.
    case settings

    /// SwiftUI `WindowGroup`/`Window` scene ID; `settings` is legacy and has no Mac scene.
    public var sceneID: String {
        switch self {
        case .main: "main"
        case .annotate: "annotate"
        case .settings: "settings"
        }
    }

    /// `openWindow(value:)` 的去重键。**相同键必须复用同一窗口**。
    ///
    /// Legacy `settings` has a global key; annotation windows are keyed by shot ID.
    public var dedupeKey: String {
        switch self {
        case .main(let b): "main:\(b)"
        case .annotate(let s): "annotate:\(s)"
        case .settings: "settings"
        }
    }

    /// 该目标是否允许多个实例同时存在。
    public var allowsMultipleInstances: Bool {
        switch self {
        case .main: true       // 不同 boundary 各一个
        case .annotate: true   // 不同截图各一个
        case .settings: false  // Legacy settings-window identity remains a singleton.
        }
    }
}

/// 已开窗口的登记簿——`openWindow` 的去重靠它，而不是靠 SwiftUI 猜。
///
/// SwiftUI 的 `Window` 天然单例，但 `WindowGroup` 会按 value 开新窗；
/// 要实现 AC-20 的"复用"，需要知道某个 value 是否已有窗口在。
public final class WindowRegistry: @unchecked Sendable {
    private let lock = NSLock()
    private var open: Set<String> = []

    public init() {}

    /// 请求打开某窗口。返回 `true` = 需要新开；`false` = 已存在，应聚焦而非重开。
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
