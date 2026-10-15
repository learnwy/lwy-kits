import Foundation

/// User-configurable settings, shared by both platforms (all settings other than the AC-21 theme).
///
/// Separate from `AppTheme`: the theme belongs to LwyDesign (it affects rendering), while this
/// is **behavior** configuration. Putting everything in `@AppStorage` would scatter key names
/// across views, so changing one key would need a global search; collect them in one place.
public struct AppSettings: Sendable, Equatable, Codable {
    /// Screenshot save directory. `nil` = not configured yet (first run needs onboarding).
    ///
    /// Uses bookmark data rather than a path string: under the Mac sandbox, a directory the user
    /// picked needs a **security-scoped bookmark** to stay accessible after the next launch; a
    /// stored path string stops working after a restart.
    public var captureDirBookmark: Data?
    /// Automatically copy to the clipboard after a screenshot.
    public var captureCopiesToClipboard: Bool
    /// Automatically sync to paired devices after a screenshot.
    public var captureSyncsToPeers: Bool
    /// Clipboard history limit; the oldest entries are discarded beyond it.
    public var historyLimit: Int
    /// Clipboard polling interval (milliseconds). C-1: macOS has no change notification, so polling is the only option.
    public var pollIntervalMillis: Int
    /// Region-screenshot hotkey (for display; the actual registration lives in the app layer).
    public var captureHotkey: String
    /// Whether to show an icon in the Dock.
    ///
    /// `true` = regular app: **reachable with ⌘-Tab**, with a Dock icon.
    /// `false` = accessory app (`LSUIElement`): menu bar only, no Dock slot, absent from ⌘-Tab.
    ///
    /// This is not a pure preference: it determines `NSApp.activationPolicy`, and **only
    /// `.regular` apps appear in ⌘-Tab**. Hiding a menu-bar tool is tidier by default, but then
    /// there is no keyboard way back to the main window. So it is user-selectable and defaults
    /// to shown (the user explicitly asked for ⌘-Tab).
    public var showsDockIcon: Bool
    /// Keep the Mac display powered on while lwy is running.
    public var keepDisplayAwake: Bool

    public static let `default` = AppSettings(
        captureDirBookmark: nil,
        captureCopiesToClipboard: true,
        captureSyncsToPeers: true,
        historyLimit: 500,
        pollIntervalMillis: 500,
        captureHotkey: "⇧⌘5",
        showsDockIcon: true,
        keepDisplayAwake: false
    )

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

    /// Whether first-run onboarding is still needed (AC-25: without a configured save directory,
    /// screenshots must not silently go to some guessed location).
    public var needsOnboarding: Bool { captureDirBookmark == nil }

    /// Valid range for the polling interval. Too small wastes CPU, too large misses copies.
    public static let minPollMillis = 200
    public static let maxPollMillis = 5000

    /// Clamps to the valid range. **Stored values are not trusted** (hand-edited plists and
    /// downgrade installs can both write out-of-range values).
    public var sanitized: AppSettings {
        var s = self
        s.pollIntervalMillis = min(Self.maxPollMillis, max(Self.minPollMillis, pollIntervalMillis))
        s.historyLimit = min(10000, max(10, historyLimit))
        return s
    }
}

/// Settings persistence. Mirrors `ThemeStorage`: a corrupt value falls back to the default,
/// without crashing or guessing.
public enum SettingsStore {
    public static let key = "lwy.appSettings"

    private static let log = LwyLog.kit.logger("settings")

    public static func load(_ defaults: UserDefaults = .standard) -> AppSettings {
        guard let data = defaults.data(forKey: key) else { return .default }
        do {
            return try JSONDecoder().decode(AppSettings.self, from: data).sanitized
        } catch {
            log.error("stored settings unreadable, using defaults: \(LwyLog.code(of: error), privacy: .public)")
            return .default
        }
    }

    public static func save(_ s: AppSettings, to defaults: UserDefaults = .standard) {
        do {
            try defaults.set(JSONEncoder().encode(s.sanitized), forKey: key)
        } catch {
            log.error("settings not saved: \(LwyLog.code(of: error), privacy: .public)")
        }
    }
}
