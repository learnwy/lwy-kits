import Foundation
import LwyCore
import LwyI18n

/// The presentation hint a native host passes to an embedded web document, in the same grammar
/// the web app uses for its iframes (docs/arch/05-web-base.md): `embedded=1` plus
/// `mode=system|light|dark`, a `palette` from ``AppPalette``, `lang=system|en|zh-CN`, and the
/// regional preferences (``regionalParameters``: `region`, `tz`, `currency`, `units`, `temp`,
/// `hour`, `week`). It carries presentation only, never credentials, tokens, or identity.
public struct EmbeddedPresentation: Equatable, Sendable {
    public var theme: AppTheme
    public var palette: AppPalette
    public var language: AppLanguage
    public var regional: RegionalSettings

    public init(theme: AppTheme, palette: AppPalette, language: AppLanguage, regional: RegionalSettings = .system) {
        self.theme = theme
        self.palette = palette
        self.language = language
        self.regional = regional
    }

    /// Accepts the raw `@AppStorage` strings of the settings keys; an unknown value falls back to
    /// the same default the settings use.
    public init(themeValue: String, paletteValue: String, languageValue: String,
                regional: RegionalSettings = .system) {
        self.init(theme: AppTheme(rawValue: themeValue) ?? .system,
                  palette: AppPalette(persistedRawValue: paletteValue) ?? .cobalt,
                  language: AppLanguage(rawValue: languageValue) ?? .system,
                  regional: regional)
    }

    /// The query parameter of each regional preference (the web `presentationHintParameters`).
    public static let regionalParameters: [(field: RegionalField, name: String)] = [
        (.region, "region"), (.timeZone, "tz"), (.currency, "currency"), (.measurement, "units"),
        (.temperature, "temp"), (.hourCycle, "hour"), (.weekStart, "week"),
    ]

    /// The web vocabulary names Simplified Chinese `zh-CN`; Apple stores `zh-Hans`.
    public var webLanguage: String { Self.webLanguage(language) }

    /// The one mapping from the Apple language setting to the web `lang` value; the hint builder
    /// and `isHintQuery` both read it.
    static func webLanguage(_ language: AppLanguage) -> String {
        switch language {
        case .system: "system"
        case .english: "en"
        case .simplifiedChinese: "zh-CN"
        }
    }

    public var queryItems: [URLQueryItem] {
        [URLQueryItem(name: "embedded", value: "1"), URLQueryItem(name: "mode", value: theme.rawValue),
         URLQueryItem(name: "palette", value: palette.rawValue), URLQueryItem(name: "lang", value: webLanguage)]
            + Self.regionalParameters.map { URLQueryItem(name: $0.name, value: regional[$0.field]) }
    }

    /// The document URL with this hint as its whole query, keeping an optional fragment (the
    /// reader's current page) so a reload after a presentation change stays in place.
    public func url(for document: URL, fragment: String? = nil) -> URL {
        guard var parts = URLComponents(url: document, resolvingAgainstBaseURL: false) else { return document }
        parts.queryItems = queryItems
        parts.fragment = fragment
        return parts.url ?? document
    }

    /// Whether a query is absent or exactly a well-formed hint. A navigation policy uses this to
    /// admit the bundled document under its hint and nothing else.
    public static func isHintQuery(_ query: String?) -> Bool {
        guard let query else { return true }
        var probe = URLComponents()
        probe.percentEncodedQuery = query
        guard let items = probe.queryItems, !items.isEmpty else { return false }
        var seen = Set<String>()
        for item in items {
            guard seen.insert(item.name).inserted, let value = item.value,
                  let accepts = hintValues[item.name], accepts(value) else { return false }
        }
        return seen.contains("embedded")
    }

    /// The validator of each hint parameter's value; a name absent here is not part of the hint.
    private static let hintValues: [String: @Sendable (String) -> Bool] = {
        var values: [String: @Sendable (String) -> Bool] = [
            "embedded": { $0 == "1" },
            "mode": { AppTheme(rawValue: $0) != nil },
            "palette": { AppPalette(persistedRawValue: $0) != nil },
            "lang": { AppLanguage.allCases.map(webLanguage).contains($0) },
        ]
        for (field, name) in regionalParameters {
            values[name] = { field.accepts($0) }
        }
        return values
    }()
}
