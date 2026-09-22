import SwiftUI
import LwyI18n

public enum AppPalette: String, CaseIterable, Sendable, Codable {
    case cobalt, tide, slate, plum
    public static let storageKey = "lwy.appPalette"

    public static func load(_ defaults: UserDefaults = .standard) -> Self {
        defaults.string(forKey: storageKey).flatMap(Self.init(rawValue:)) ?? .cobalt
    }

    public var label: LocalizedStringResource {
        switch self {
        case .cobalt: L.key("palette.cobalt")
        case .tide: L.key("palette.tide")
        case .slate: L.key("palette.slate")
        case .plum: L.key("palette.plum")
        }
    }

    public var accent: Color {
        switch self {
        case .cobalt: Color(red: 0.086, green: 0.467, blue: 1.0)
        case .tide: Color(red: 0.08, green: 0.51, blue: 0.49)
        case .slate: Color(red: 0.38, green: 0.45, blue: 0.54)
        case .plum: Color(red: 0.61, green: 0.36, blue: 0.58)
        }
    }

    /// Brighter accents retain text and control contrast on dark surfaces.
    public func accent(colorScheme: ColorScheme) -> Color {
        guard colorScheme == .dark else { return accent }
        return switch self {
        case .cobalt: Color(red: 0.39, green: 0.66, blue: 1.0)
        case .tide: Color(red: 0.31, green: 0.75, blue: 0.72)
        case .slate: Color(red: 0.67, green: 0.73, blue: 0.82)
        case .plum: Color(red: 0.80, green: 0.58, blue: 0.77)
        }
    }

    public func canvas(colorScheme: ColorScheme) -> Color {
        if colorScheme == .dark {
            switch self {
            case .cobalt: Color(red: 0.08, green: 0.10, blue: 0.14)
            case .tide: Color(red: 0.07, green: 0.11, blue: 0.12)
            case .slate: Color(red: 0.10, green: 0.11, blue: 0.13)
            case .plum: Color(red: 0.13, green: 0.08, blue: 0.13)
            }
        } else {
            switch self {
            case .cobalt: Color(red: 0.95, green: 0.96, blue: 0.98)
            case .tide: Color(red: 0.94, green: 0.97, blue: 0.95)
            case .slate: Color(red: 0.94, green: 0.95, blue: 0.97)
            case .plum: Color(red: 0.97, green: 0.94, blue: 0.96)
            }
        }
    }

    public func surface(colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? Color.white.opacity(0.04) : Color.white.opacity(0.85)
    }
}

public enum AppLayout: String, CaseIterable, Sendable, Codable {
    case workspace, focus
    public static let storageKey = "lwy.appLayout"

    public static func load(_ defaults: UserDefaults = .standard) -> Self {
        defaults.string(forKey: storageKey).flatMap(Self.init(rawValue:)) ?? .workspace
    }

    public var label: LocalizedStringResource {
        switch self {
        case .workspace: L.key("layout.workspace")
        case .focus: L.key("layout.focus")
        }
    }
    public var icon: AppIcon { self == .workspace ? .sidebar : .focus }
}

private struct PaletteKey: EnvironmentKey { static let defaultValue = AppPalette.cobalt }
public extension EnvironmentValues {
    var appPalette: AppPalette {
        get { self[PaletteKey.self] }
        set { self[PaletteKey.self] = newValue }
    }
}

/// Environment changes preserve child identity and in-memory drafts.
private struct AppPresentation: ViewModifier {
    @Environment(\.colorScheme) private var systemColorScheme
    @AppStorage(ThemeStorage.key) private var mode = AppTheme.system.rawValue
    @AppStorage(AppPalette.storageKey) private var palette = AppPalette.cobalt.rawValue
    @AppStorage(AppLanguage.storageKey) private var language = AppLanguage.system.rawValue

    func body(content: Content) -> some View {
        let selectedPalette = AppPalette(rawValue: palette) ?? .cobalt
        let selectedScheme = (AppTheme(rawValue: mode) ?? .system).colorScheme
        content
            .preferredColorScheme(selectedScheme)
            .tint(selectedPalette.accent(colorScheme: selectedScheme ?? systemColorScheme))
            .environment(\.appPalette, selectedPalette)
            .environment(\.locale, (AppLanguage(rawValue: language) ?? .system).locale)
    }
}

public extension View {
    func appPresentation() -> some View { modifier(AppPresentation()) }
}
