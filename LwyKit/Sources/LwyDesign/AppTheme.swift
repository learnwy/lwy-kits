import SwiftUI
import LwyI18n

/// 应用主题：跟随系统 / 强制浅色 / 强制深色（AC-21）。
///
/// 三态而非布尔：`system` 不是"某个默认值"，而是**主动跟随**——用户改系统外观时应用要跟着变。
/// 布尔表达不了这个区别。
public enum AppTheme: String, CaseIterable, Sendable, Codable {
    case system, light, dark

    /// 交给 SwiftUI 的 `.preferredColorScheme`。`system` → `nil` = 不覆盖。
    public var colorScheme: ColorScheme? {
        switch self {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }

    /// 设置界面里的显示名。文案住在 LwyI18n，此处只引用（AC-23）。
    public var label: LocalizedStringResource {
        switch self {
        case .system: L.themeSystem
        case .light: L.themeLight
        case .dark: L.themeDark
        }
    }
}

/// 主题持久化。两个 app target 共用，故住在包里而非各自 app。
public enum ThemeStorage {
    public static let key = "lwy.appTheme"

    /// 读当前主题；无存储或值损坏时回退 `.system`（**不崩、不猜**）。
    public static func load(_ defaults: UserDefaults = .standard) -> AppTheme {
        guard let raw = defaults.string(forKey: key), let t = AppTheme(rawValue: raw) else {
            return .system
        }
        return t
    }

    public static func save(_ theme: AppTheme, to defaults: UserDefaults = .standard) {
        defaults.set(theme.rawValue, forKey: key)
    }
}
