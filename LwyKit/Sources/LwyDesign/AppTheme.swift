import LwyI18n
import SwiftUI

/// App theme: follow the system / force light / force dark (AC-21).
///
/// Three states rather than a boolean: `system` is not "some default value" but **actively
/// following**: when the user changes the system appearance the app must follow.
/// A boolean cannot express that difference.
public enum AppTheme: String, CaseIterable, Sendable, Codable {
    case system, light, dark

    /// Handed to SwiftUI's `.preferredColorScheme`. `system` → `nil` = no override.
    public var colorScheme: ColorScheme? {
        switch self {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }

    /// Display name in the settings UI. The copy lives in LwyI18n; this only references it (AC-23).
    public var label: LocalizedStringResource {
        switch self {
        case .system: L.themeSystem
        case .light: L.themeLight
        case .dark: L.themeDark
        }
    }
}

/// Theme persistence. Shared by both app targets, so it lives in the package rather than in each app.
public enum ThemeStorage {
    public static let key = "lwy.appTheme"

    /// Reads the current theme; falls back to `.system` when nothing is stored or the value is
    /// corrupt (**no crash, no guessing**).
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
