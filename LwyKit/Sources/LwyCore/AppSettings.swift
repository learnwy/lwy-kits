import Foundation

/// 用户可配置项——两端共享（AC-21 主题之外的其余设置）。
///
/// 独立于 `AppTheme`：主题是 LwyDesign 的事（影响渲染），这里是**行为**配置。
/// 都放 `@AppStorage` 会让键名散落在视图里，改一个键要全局搜——收成一处。
public struct AppSettings: Sendable, Equatable, Codable {
    /// 截图保存目录。`nil` = 尚未配置（首次运行需引导）。
    ///
    /// 用书签数据而非路径字符串：Mac 沙盒下用户选的目录需要**安全作用域书签**
    /// 才能在下次启动后继续访问，存路径字符串重启就失效。
    public var captureDirBookmark: Data?
    /// 截图后自动复制到剪贴板。
    public var captureCopiesToClipboard: Bool
    /// 截图后自动同步到已配对设备。
    public var captureSyncsToPeers: Bool
    /// 剪贴板历史上限；超出后丢弃最旧的。
    public var historyLimit: Int
    /// 剪贴板轮询间隔（毫秒）。C-1：macOS 无变更通知，只能轮询。
    public var pollIntervalMillis: Int
    /// 区域截图快捷键（显示用；实际注册在 app 层）。
    public var captureHotkey: String
    /// 是否在 Dock 显示图标。
    ///
    /// `true` = 常规应用：**能被 ⌘-Tab 切换到**，Dock 有图标。
    /// `false` = 配件应用（`LSUIElement`）：只在菜单栏，不占 Dock、不进 ⌘-Tab。
    ///
    /// 这不是纯偏好——它决定 `NSApp.activationPolicy`，而**只有 `.regular` 的应用
    /// 才会出现在 ⌘-Tab 里**。菜单栏工具默认藏起来更清爽，但那样就没法用键盘切回主界面。
    /// 故做成用户可选，默认显示（用户明确要了 ⌘-Tab）。
    public var showsDockIcon: Bool
    /// Keep the Mac display powered on while lwy is running. Does not override manual lock or policy.
    public var keepDisplayAwake: Bool

    public static let `default` = AppSettings(
        captureDirBookmark: nil,
        captureCopiesToClipboard: true,
        captureSyncsToPeers: true,
        historyLimit: 500,
        pollIntervalMillis: 500,
        captureHotkey: "⇧⌘5",
        showsDockIcon: true,
        keepDisplayAwake: false)

    public init(captureDirBookmark: Data?, captureCopiesToClipboard: Bool,
                captureSyncsToPeers: Bool, historyLimit: Int,
                pollIntervalMillis: Int, captureHotkey: String,
                showsDockIcon: Bool = true,
                keepDisplayAwake: Bool = false) {
        self.captureDirBookmark = captureDirBookmark
        self.captureCopiesToClipboard = captureCopiesToClipboard
        self.captureSyncsToPeers = captureSyncsToPeers
        self.historyLimit = historyLimit
        self.pollIntervalMillis = pollIntervalMillis
        self.captureHotkey = captureHotkey
        self.showsDockIcon = showsDockIcon
        self.keepDisplayAwake = keepDisplayAwake
    }

    private enum CodingKeys: String, CodingKey {
        case captureDirBookmark, captureCopiesToClipboard, captureSyncsToPeers
        case historyLimit, pollIntervalMillis, captureHotkey, showsDockIcon, keepDisplayAwake
    }

    public init(from decoder: any Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        captureDirBookmark = try values.decodeIfPresent(Data.self, forKey: .captureDirBookmark)
        captureCopiesToClipboard = try values.decode(Bool.self, forKey: .captureCopiesToClipboard)
        captureSyncsToPeers = try values.decode(Bool.self, forKey: .captureSyncsToPeers)
        historyLimit = try values.decode(Int.self, forKey: .historyLimit)
        pollIntervalMillis = try values.decode(Int.self, forKey: .pollIntervalMillis)
        captureHotkey = try values.decode(String.self, forKey: .captureHotkey)
        showsDockIcon = try values.decodeIfPresent(Bool.self, forKey: .showsDockIcon) ?? true
        keepDisplayAwake = try values.decodeIfPresent(Bool.self, forKey: .keepDisplayAwake) ?? false
    }

    /// 是否还需要首次引导（AC-25：没配保存目录就不该默默截图到某个猜测的位置）。
    public var needsOnboarding: Bool { captureDirBookmark == nil }

    /// 轮询间隔的合法区间。太小空耗 CPU，太大丢复制。
    public static let minPollMillis = 200
    public static let maxPollMillis = 5000

    /// 夹取到合法区间——**不信任存储值**（手改 plist、降级安装都可能写进越界值）。
    public var sanitized: AppSettings {
        var s = self
        s.pollIntervalMillis = min(Self.maxPollMillis, max(Self.minPollMillis, pollIntervalMillis))
        s.historyLimit = min(10_000, max(10, historyLimit))
        return s
    }
}

/// 设置持久化。与 `ThemeStorage` 同构：损坏值回退默认，不崩不猜。
public enum SettingsStore {
    public static let key = "lwy.appSettings"

    public static func load(_ defaults: UserDefaults = .standard) -> AppSettings {
        guard let data = defaults.data(forKey: key),
              let s = try? JSONDecoder().decode(AppSettings.self, from: data)
        else { return .default }
        return s.sanitized
    }

    public static func save(_ s: AppSettings, to defaults: UserDefaults = .standard) {
        guard let data = try? JSONEncoder().encode(s.sanitized) else { return }
        defaults.set(data, forKey: key)
    }
}
