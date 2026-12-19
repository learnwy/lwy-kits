import Foundation

/// Only a language preference is stored; translation never requires a service.
public enum AppLanguage: String, CaseIterable, Sendable, Codable {
    case system, english = "en", simplifiedChinese = "zh-Hans"

    public static let storageKey = "lwy.appLanguage"

    public static func load(_ defaults: UserDefaults = .standard) -> AppLanguage {
        defaults.string(forKey: storageKey).flatMap(Self.init(rawValue:)) ?? .system
    }

    public var locale: Locale { self == .system ? .autoupdatingCurrent : Locale(identifier: rawValue) }

    public var label: LocalizedStringResource {
        switch self {
        case .system: L.key(.languageSystem)
        case .english: L.key(.languageEnglish)
        case .simplifiedChinese: L.key(.languageChinese)
        }
    }
}
