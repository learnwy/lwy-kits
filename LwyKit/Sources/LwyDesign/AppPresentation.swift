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

    // Values come from design/tokens.json through the generated `LwyTokens`, so they equal the
    // console's CSS variables for the same palette and mode.

    /// The light-mode accent.
    public var accent: Color {
        LwyTokens.color(.accent, palette: self, scheme: .light)
    }

    /// Brighter accents retain text and control contrast on dark surfaces.
    public func accent(colorScheme: ColorScheme) -> Color {
        LwyTokens.color(.accent, palette: self, scheme: colorScheme)
    }

    /// The window background: the `bg` role.
    public func canvas(colorScheme: ColorScheme) -> Color {
        LwyTokens.color(.bg, palette: self, scheme: colorScheme)
    }

    /// Cards and panels: the `panel` role.
    public func surface(colorScheme: ColorScheme) -> Color {
        LwyTokens.color(.panel, palette: self, scheme: colorScheme)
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
