import LwyDaemon
import LwyDesign
import SwiftUI

/// Navigation groups are structural; each tool remains an independently addressable feature.
/// The catalog groups come first, exactly the generated `NavGroup` (LwyDaemon, from the Rust
/// contract) in its order, which is navigation order; `workspace` is last, the group of a hosted
/// feature whose manifest names a group this client does not know.
public enum ClientFeatureGroup: String, CaseIterable, Sendable {
    case dashboard, manage, learn, work, review, runtime, tools, design, productivity, life, device, research
    case featureWiki = "feature-wiki"
    case workspace

    /// The shell group of a contract group: the case of the same spelling (`catalogGroups` in the
    /// tests holds every contract group to one).
    public init(_ group: NavGroup) {
        self = Self(rawValue: group.rawValue) ?? .workspace
    }

    /// The contract group, or `nil` for the fallback group `workspace`.
    public var navGroup: NavGroup? { NavGroup(rawValue: rawValue) }
}

/// A product's feature catalog as the shell uses it: each catalog id with its navigation group,
/// in catalog order. The product injects it (lwy passes `.empty` since its features arrive from
/// the daemon's extension registry at runtime); the shell never compiles a product's catalog in.
public struct ClientFeatureCatalog: Sendable {
    /// One catalog feature: its id and the navigation group the catalog assigns it.
    public struct Entry: Equatable, Sendable {
        public let id: String
        public let group: ClientFeatureGroup

        public init(id: String, group: ClientFeatureGroup) {
            self.id = id
            self.group = group
        }
    }

    /// No catalog: every feature keeps its registered group and registration order.
    public static let empty = ClientFeatureCatalog([])

    /// Entries in catalog order.
    public let entries: [Entry]
    private let positions: [String: Int]

    /// `entries` in catalog order; a repeated id keeps its first position and group.
    public init(_ entries: [Entry]) {
        self.entries = entries
        positions = Dictionary(entries.enumerated().map { ($0.element.id, $0.offset) },
                               uniquingKeysWith: { first, _ in first })
    }

    /// The catalog's group for `id`, or `nil` when the catalog does not name it.
    public func group(of id: String) -> ClientFeatureGroup? {
        positions[id].map { entries[$0].group }
    }

    /// The position of `id` in catalog order, or `nil` when the catalog does not name it.
    public func position(of id: String) -> Int? { positions[id] }
}

/// The host registers feature views; the shared shell never imports their implementations.
@MainActor
public struct ClientFeature: Identifiable {
    /// Where a feature comes from: compiled into the product, or hosted from the daemon's
    /// extension registry (placed by the daemon's menu).
    public enum Source: Sendable {
        case compiled, hosted
    }

    public let id: String
    /// Former ids of a renamed feature. A selection request or unsaved-draft marker that still
    /// names an old id resolves to `id`.
    public let aliases: [String]
    public fileprivate(set) var title: String
    public let icon: AppIcon
    /// The registered group. `ClientFeatureRegistry` replaces it with the menu's group for a
    /// hosted feature the menu lists, else with the catalog's group for a feature whose id the
    /// catalog names, so a registry's features carry their effective group.
    public fileprivate(set) var group: ClientFeatureGroup
    /// The boundary label the menu shows beside the title, present only where two items of one
    /// group share a title; set by `ClientFeatureRegistry` from the menu.
    public fileprivate(set) var badge: String?
    public let source: Source
    public let refreshesWithConnection: Bool
    private let localizedTitle: LocalizedStringResource?
    /// Wording from a locale-keyed runtime source (a hosted feature's menu or manifest titles)
    /// rather than the string catalog; `title(locale:)` resolves through it.
    private var titleResolver: ((Locale) -> String)?
    let content: @MainActor (ClientSession) -> AnyView

    /// The SF Symbol of ``icon``.
    public var systemImage: String { icon.systemImage }

    /// A compiled feature: a catalog title, an icon from the shared vocabulary, and the
    /// navigation group it belongs to.
    public init(id: String, aliases: [String] = [], title: LocalizedStringResource, icon: AppIcon,
                group: ClientFeatureGroup,
                refreshesWithConnection: Bool = true,
                content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        self.aliases = aliases
        self.title = String(localized: title)
        localizedTitle = title
        titleResolver = nil
        self.icon = icon
        self.group = group
        source = .compiled
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    /// A hosted feature, registered at runtime from the daemon's extension registry, whose title
    /// comes from `title(locale)`, so the shell shows it in the app's language like a
    /// catalog-titled feature.
    init(id: String, title: @escaping (Locale) -> String, icon: AppIcon,
         group: ClientFeatureGroup, refreshesWithConnection: Bool,
         content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        aliases = []
        self.title = title(.current)
        localizedTitle = nil
        titleResolver = title
        self.icon = icon
        self.group = group
        source = .hosted
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    public func title(locale: Locale) -> String {
        if let titleResolver { return titleResolver(locale) }
        guard var resource = localizedTitle else { return title }
        resource.locale = locale
        return String(localized: resource)
    }

    /// Take the menu's placement and wording: its group, its badge, and its titles.
    fileprivate mutating func place(_ item: MenuItem, in group: ClientFeatureGroup) {
        self.group = group
        badge = item.badge
        titleResolver = { item.title(for: $0) }
        title = item.title(for: .current)
    }
}

public enum ClientFeatureRegistrationError: Error, Equatable {
    case emptyID
    case duplicateID(String)
    /// An alias names a registered id or another alias.
    case aliasCollision(String)
}

/// Validate the complete host assembly before handing identities to SwiftUI or the dirty guard.
/// The registry is the single owner of a feature's effective navigation group: the menu's group
/// for a hosted feature the daemon's menu lists, else the catalog's group for a catalog id,
/// otherwise the registered group.
///
/// The daemon's menu (`/api/menu`) arrives in final order and is rendered, never sorted (lwy
/// arch/21): hosted features take the menu's groups and order; compiled features follow them in
/// their group (catalog ids in catalog order, then the rest in registration order); a hosted
/// feature the menu does not list comes last in its declared group.
@MainActor
public struct ClientFeatureRegistry {
    /// Registered features in registration order, each with its effective group. Navigation
    /// order within a group comes from `features(in:)`.
    public let features: [ClientFeature]
    /// Former id → current id, across every registered feature.
    public let aliases: [String: String]
    /// The product's catalog, which owns the group and order of every id it names.
    public let catalog: ClientFeatureCatalog
    /// The groups the menu names, in its order (every boundary group without a catalog group is
    /// the fallback `workspace`).
    private let menuGroups: [ClientFeatureGroup]
    /// The hosted feature ids the menu lists, in its order, by the group it places them in.
    private let menuItems: [ClientFeatureGroup: [String]]

    /// `menu` is the daemon's menu; `nil` (no daemon menu) leaves hosted features in their
    /// declared groups in registration order.
    public init(features: [ClientFeature], catalog: ClientFeatureCatalog, menu: LwyDaemon.Menu? = nil) throws {
        var ids = Set<String>()
        for feature in features {
            guard !Self.isBlank(feature.id) else { throw ClientFeatureRegistrationError.emptyID }
            guard ids.insert(feature.id).inserted else {
                throw ClientFeatureRegistrationError.duplicateID(feature.id)
            }
        }
        var aliases: [String: String] = [:]
        for feature in features {
            for alias in feature.aliases {
                guard !Self.isBlank(alias) else { throw ClientFeatureRegistrationError.emptyID }
                guard !ids.contains(alias), aliases[alias] == nil else {
                    throw ClientFeatureRegistrationError.aliasCollision(alias)
                }
                aliases[alias] = feature.id
            }
        }
        let layout = MenuLayout(menu, hosted: Set(features.filter { $0.source == .hosted }.map(\.id)))
        self.features = features.map { feature in
            var resolved = feature
            if let placement = layout.placements[feature.id] {
                resolved.place(placement.item, in: placement.group)
            } else {
                resolved.group = Self.effectiveGroup(of: feature, in: catalog)
            }
            return resolved
        }
        self.aliases = aliases
        self.catalog = catalog
        menuGroups = layout.groups
        menuItems = layout.items
    }

    /// The menu read against the hosted feature ids: its groups, and each listed item's group.
    private struct MenuLayout {
        var placements: [String: (item: MenuItem, group: ClientFeatureGroup)] = [:]
        var groups: [ClientFeatureGroup] = []
        var items: [ClientFeatureGroup: [String]] = [:]

        init(_ menu: LwyDaemon.Menu?, hosted: Set<String>) {
            for menuGroup in menu?.groups ?? [] {
                let group = menuGroup.group.map(ClientFeatureGroup.init) ?? .workspace
                if !groups.contains(group) { groups.append(group) }
                // A menu item without a hosted feature (a web-app-only route, an id a compiled
                // feature owns, a feature this client cannot read) is skipped.
                for item in menuGroup.items where hosted.contains(item.id) && placements[item.id] == nil {
                    placements[item.id] = (item, group)
                    items[group, default: []].append(item.id)
                }
            }
        }
    }

    /// The hosted features in `features` the menu does not list; every one with no menu.
    public static func unlisted(_ features: [ClientFeature], in menu: LwyDaemon.Menu?) -> [ClientFeature] {
        let listed = Set((menu?.groups ?? []).flatMap { $0.items.map(\.id) })
        return features.filter { $0.source == .hosted && !listed.contains($0.id) }
    }

    /// The catalog's group when `catalog` names `feature.id`, otherwise the registered group.
    public static func effectiveGroup(of feature: ClientFeature, in catalog: ClientFeatureCatalog) -> ClientFeatureGroup {
        catalog.group(of: feature.id) ?? feature.group
    }

    /// The feature selected when the workspace opens: the first registered one, independent of
    /// navigation group order.
    public var initialSelection: String? { features.first?.id }

    /// Groups with at least one feature, in navigation order (`workspace` last): the groups the
    /// menu names in its order, with each group only compiled features fill merged in at its
    /// catalog position. An empty group is not shown.
    public var groups: [ClientFeatureGroup] {
        let present = ClientFeatureGroup.allCases.filter { group in features.contains { $0.group == group } }
        let served = menuGroups.filter(present.contains)
        var others = present.filter { !served.contains($0) }[...]
        var merged: [ClientFeatureGroup] = []
        for group in served {
            while let next = others.first, Self.rank(next) < Self.rank(group) {
                merged.append(next)
                others.removeFirst()
            }
            merged.append(group)
        }
        return merged + others
    }

    private static func rank(_ group: ClientFeatureGroup) -> Int {
        ClientFeatureGroup.allCases.firstIndex(of: group) ?? ClientFeatureGroup.allCases.count
    }

    /// The registered id for `id` or one of its aliases; `nil` when neither is registered.
    public func canonicalID(for id: String) -> String? {
        if features.contains(where: { $0.id == id }) { return id }
        return aliases[id]
    }

    /// A group's features in navigation order, owned here rather than by `features`, which keeps
    /// registration order: the hosted features the menu lists, in the menu's order; then the
    /// other features the catalog names, in catalog (depth-first) order; then the other compiled
    /// features in registration order; last the hosted features the menu does not list, in
    /// registration order.
    public func features(in group: ClientFeatureGroup) -> [ClientFeature] {
        let members = features.filter { $0.group == group }
        let byID = Dictionary(members.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
        let listed = (menuItems[group] ?? []).compactMap { byID[$0] }
        let listedIDs = Set(listed.map(\.id))
        let rest = members.filter { !listedIDs.contains($0.id) }
        let named = rest.compactMap { feature in catalog.position(of: feature.id).map { ($0, feature) } }
            .sorted { $0.0 < $1.0 }.map(\.1)
        let unnamed = rest.filter { catalog.position(of: $0.id) == nil }
        return listed + named + unnamed.filter { $0.source == .compiled } + unnamed.filter { $0.source == .hosted }
    }

    private static func isBlank(_ id: String) -> Bool {
        id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }
}
