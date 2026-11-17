import Foundation
import LwyCore
import LwyDaemon
import LwyDesign

private let log = LwyLog.kit.logger("extension-catalog")

// `ExtensionEntry` and `ExtensionFeatureEntry` are the daemon's wire types, generated from the
// Rust contract (`DaemonWire.generated.swift` in LwyDaemon); this file adds the shell's reading
// of them.

public extension ExtensionFeatureEntry {
    /// The bundle file the feature's path names (`algorithm-lab.html`), else `index.html`.
    var bundleDocument: String {
        let last = URLComponents(string: path)?.path.split(separator: "/").last.map(String.init) ?? ""
        return last.contains(".") ? last : "index.html"
    }

    /// The catalog group the manifest declared; an unknown one lands in the compatibility group.
    var navigationGroup: ClientFeatureGroup { NavGroup(rawValue: group).map(ClientFeatureGroup.init) ?? .workspace }

    /// The title in `locale`: the manifest's map by language tag (Apple's `zh-Hans` and the
    /// web's `zh-CN` both resolve Simplified Chinese), else the wire-language `menu`.
    func title(for locale: Locale) -> String {
        localizedTitle(titles, fallback: menu, locale: locale)
    }
}

public extension MenuItem {
    /// The title in `locale`, read as a hosted feature's manifest title is: `titles` by language
    /// tag, else the wire-language `menu`.
    func title(for locale: Locale) -> String {
        localizedTitle(titles, fallback: menu, locale: locale)
    }
}

/// `titles` by `locale`'s language tag (Apple's `zh-Hans` and the web's `zh-CN` both resolve
/// Simplified Chinese), else `fallback`.
private func localizedTitle(_ titles: [String: String]?, fallback: String, locale: Locale) -> String {
    let tags: [String] = switch locale.language.languageCode?.identifier {
    case "zh": ["zh-Hans", "zh-CN", "zh"]
    case let code?: [code]
    default: []
    }
    return tags.lazy.compactMap { titles?[$0] }.first ?? fallback
}

/// A menu group whose catalog group this client may not know: an unknown one reads as absent,
/// so its items land in the fallback group rather than failing the whole menu.
private struct TolerantMenuGroup: Decodable {
    let group: MenuGroup

    private enum CodingKeys: String, CodingKey {
        case group, items, label
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let catalogGroup = try? container.decodeIfPresent(NavGroup.self, forKey: .group)
        if catalogGroup == nil, container.contains(.group) {
            log.notice("menu group unknown to this client; using the fallback group")
        }
        group = try MenuGroup(label: container.decode(String.self, forKey: .label),
                              items: container.decode([MenuItem].self, forKey: .items),
                              group: catalogGroup)
    }
}

private struct TolerantMenu: Decodable {
    let groups: [TolerantMenuGroup]
}

/// A registry entry whose features decode one by one (``ExtensionCatalog/decode(_:)``).
private struct TolerantEntry: Decodable {
    let entry: ExtensionEntry

    private enum CodingKeys: String, CodingKey {
        case id, boundary, edition, features, service
    }

    init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let features = try container.decode([TolerantFeature].self, forKey: .features)
        let skipped = features.filter { $0.feature == nil }.count
        if skipped > 0 { log.notice("registry features skipped: \(skipped, privacy: .public)") }
        entry = try ExtensionEntry(id: container.decode(String.self, forKey: .id),
                                   boundary: container.decode(String.self, forKey: .boundary),
                                   edition: container.decode(String.self, forKey: .edition),
                                   features: features.compactMap(\.feature),
                                   service: container.decodeIfPresent(ExtensionService.self, forKey: .service))
    }
}

/// One feature, or `nil` when this client cannot read it.
private struct TolerantFeature: Decodable {
    let feature: ExtensionFeatureEntry?

    init(from decoder: any Decoder) throws {
        feature = try? ExtensionFeatureEntry(from: decoder)
    }
}

/// Decoding and URL building for the extension registry.
public enum ExtensionCatalog {
    /// Decode the `/api/extensions` body. A feature this client cannot read (a `ui` value newer
    /// than its contract) is left out rather than failing the whole registry.
    public static func decode(_ data: Data) throws -> [ExtensionEntry] {
        try JSONDecoder().decode([TolerantEntry].self, from: data).map(\.entry)
    }

    /// Decode the `/api/menu` body. A group naming a catalog group newer than this client's
    /// contract keeps its items under the fallback group rather than failing the whole menu.
    public static func decodeMenu(_ data: Data) throws -> LwyDaemon.Menu {
        try LwyDaemon.Menu(groups: JSONDecoder().decode(TolerantMenu.self, from: data).groups.map(\.group))
    }

    /// The manifest path's own query with the presentation hint: a name the hint sets replaces the
    /// path's item of that name instead of appearing twice (as the web `embeddedPath` does).
    static func query(_ own: [URLQueryItem]?, with presentation: EmbeddedPresentation) -> [URLQueryItem] {
        let hint = presentation.queryItems
        let hinted = Set(hint.map(\.name))
        return (own ?? []).filter { !hinted.contains($0.name) } + hint
    }

    /// The page the shell loads for `feature`: its path on the daemon origin, keeping the
    /// manifest's own query and fragment, with the presentation hint merged in. `nil` for a path
    /// that is not an absolute path on that origin.
    public static func url(for feature: ExtensionFeatureEntry, baseURL: URL,
                           presentation: EmbeddedPresentation) -> URL? {
        guard feature.path.hasPrefix("/"), !feature.path.hasPrefix("//"),
              var parts = URLComponents(url: baseURL, resolvingAgainstBaseURL: false),
              let page = URLComponents(string: feature.path) else { return nil }
        parts.path = page.path
        parts.queryItems = query(page.queryItems, with: presentation)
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
        parts.queryItems = query(page?.queryItems, with: presentation)
        parts.fragment = page?.fragment
        return parts.url ?? document
    }
}
