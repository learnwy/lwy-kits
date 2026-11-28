import LwyI18n
import SwiftUI

public enum AppPalette: String, CaseIterable, Sendable, Codable {
    case cobalt, crimson, diamond, classic, emerald, amber, nebula, aurora, sunset, espresso
    public static let storageKey = "lwy.appPalette"

    /// Reads both the current palette names and names saved by earlier releases.
    public init?(persistedRawValue value: String) {
        switch value {
        case "tide": self = .aurora
        case "slate": self = .classic
        case "plum": self = .nebula
        default: self.init(rawValue: value)
        }
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        let value = try container.decode(String.self)
        guard let palette = Self(persistedRawValue: value) else {
            throw DecodingError.dataCorruptedError(in: container, debugDescription: "Unknown palette: \(value)")
        }
        self = palette
    }

    public static func load(_ defaults: UserDefaults = .standard) -> Self {
        defaults.string(forKey: storageKey).flatMap(Self.init(persistedRawValue:)) ?? .cobalt
    }

    public var label: LocalizedStringResource {
        switch self {
        case .cobalt: L.key(.paletteCobalt)
        case .crimson: L.key(.paletteCrimson)
        case .diamond: L.key(.paletteDiamond)
        case .classic: L.key(.paletteClassic)
        case .emerald: L.key(.paletteEmerald)
        case .amber: L.key(.paletteAmber)
        case .nebula: L.key(.paletteNebula)
        case .aurora: L.key(.paletteAurora)
        case .sunset: L.key(.paletteSunset)
        case .espresso: L.key(.paletteEspresso)
        }
    }

    // Values come from design/tokens.json through the generated `LwyTokens`, so they equal the
    // web app's CSS variables for the same palette and mode.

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
        case .workspace: L.key(.layoutWorkspace)
        case .focus: L.key(.layoutFocus)
        }
    }

    public var icon: AppIcon { self == .workspace ? .sidebar : .focus }
}

public extension EnvironmentValues {
    @Entry var appPalette: AppPalette = .cobalt
}

/// Environment changes preserve child identity and in-memory drafts.
private struct AppPresentation: ViewModifier {
    @Environment(\.colorScheme) private var systemColorScheme
    @AppStorage(ThemeStorage.key) private var mode = AppTheme.system.rawValue
    @AppStorage(AppPalette.storageKey) private var palette = AppPalette.cobalt.rawValue
    @AppStorage(AppLanguage.storageKey) private var language = AppLanguage.system.rawValue

    func body(content: Content) -> some View {
        let selectedPalette = AppPalette(persistedRawValue: palette) ?? .cobalt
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
