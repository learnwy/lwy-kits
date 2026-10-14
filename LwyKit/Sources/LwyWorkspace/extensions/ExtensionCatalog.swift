import Foundation
import LwyDesign

/// One extension the daemon lists at `GET /api/extensions` (lwy arch/21): the package that
/// declared it, its boundary, and the navigation features it contributes.
public struct ExtensionEntry: Decodable, Equatable, Sendable {
    public let id: String
    public let boundary: String
    public let edition: String
    public let features: [ExtensionFeatureEntry]

    public init(id: String, boundary: String, edition: String, features: [ExtensionFeatureEntry]) {
        self.id = id
        self.boundary = boundary
        self.edition = edition
        self.features = features
    }
}

/// One hosted feature: the shell opens `path` on the daemon in a web view and places the entry
/// in `group`. Wording comes from `titles` in the client's locale, else `menu`.
public struct ExtensionFeatureEntry: Decodable, Equatable, Sendable {
    public let id: String
    public let menu: String
    public let path: String
    public let group: String
    public let order: Int
    public let icon: String?
    public let titles: [String: String]?
    public let needs: String
    /// `service` (proxied through the daemon) or `static` (served from `/ext/<id>/`).
    public let ui: String
    public let offline: Bool
    /// Content hash of an offline bundle; the cache keeps that bundle under this identity.
    public let snapshot: String?

    public init(id: String, menu: String, path: String, group: String, order: Int = 0, icon: String? = nil,
                titles: [String: String]? = nil, needs: String = "daemon", ui: String = "service",
                offline: Bool = false, snapshot: String? = nil) {
        self.id = id
        self.menu = menu
        self.path = path
        self.group = group
        self.order = order
        self.icon = icon
        self.titles = titles
        self.needs = needs
        self.ui = ui
        self.offline = offline
        self.snapshot = snapshot
    }

    /// The bundle file the feature's path names (`algorithm-lab.html`), else `index.html`.
    public var bundleDocument: String {
        let last = URLComponents(string: path)?.path.split(separator: "/").last.map(String.init) ?? ""
        return last.contains(".") ? last : "index.html"
    }

    /// The catalog group the manifest declared; an unknown one lands in the compatibility group.
    public var navigationGroup: ClientFeatureGroup { ClientFeatureGroup(rawValue: group) ?? .workspace }

    /// The title in `locale`: the manifest's map by language tag (Apple's `zh-Hans` and the
    /// web's `zh-CN` both resolve Simplified Chinese), else the wire-language `menu`.
    public func title(for locale: Locale) -> String {
        let tags: [String] = switch locale.language.languageCode?.identifier {
        case "zh": ["zh-Hans", "zh-CN", "zh"]
        case let code?: [code]
        default: []
        }
        return tags.lazy.compactMap { titles?[$0] }.first ?? menu
    }
}

/// Decoding and URL building for the extension registry.
public enum ExtensionCatalog {
    /// Decode the `/api/extensions` body.
    public static func decode(_ data: Data) throws -> [ExtensionEntry] {
        try JSONDecoder().decode([ExtensionEntry].self, from: data)
    }

    /// The page the shell loads for `feature`: its path on the daemon origin, keeping the
    /// manifest's own query and fragment, with the presentation hint appended. `nil` for a path
    /// that is not an absolute path on that origin.
    public static func url(for feature: ExtensionFeatureEntry, baseURL: URL,
                           presentation: EmbeddedPresentation) -> URL? {
        guard feature.path.hasPrefix("/"), !feature.path.hasPrefix("//"),
              var parts = URLComponents(url: baseURL, resolvingAgainstBaseURL: false),
              let page = URLComponents(string: feature.path) else { return nil }
        parts.path = page.path
        parts.queryItems = (page.queryItems ?? []) + presentation.queryItems
        parts.fragment = page.fragment
        return parts.url
    }

    /// The page the shell loads for `feature` from its cached bundle `document` (offline): the
    /// manifest path's own query and fragment, as online, so features sharing one bundle
    /// (`utilities.html?tool=json`) still open different pages, then the presentation hint.
    public static func offlineURL(for feature: ExtensionFeatureEntry, document: URL,
                                  presentation: EmbeddedPresentation) -> URL {
        guard var parts = URLComponents(url: document, resolvingAgainstBaseURL: false) else { return document }
        let page = URLComponents(string: feature.path)
        parts.queryItems = (page?.queryItems ?? []) + presentation.queryItems
        parts.fragment = page?.fragment
        return parts.url ?? document
    }
}
