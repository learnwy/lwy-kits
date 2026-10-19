import LwyDaemon
import LwyDesign
import SwiftUI

/// Navigation groups are structural; each tool remains an independently addressable feature.
/// The catalog groups come first, exactly the generated `NavGroup` (LwyDaemon, from the Rust
/// contract) in its order, which is navigation order; `workspace` is last, the group of a hosted
/// feature whose manifest names a group this client does not know.
public enum ClientFeatureGroup: String, CaseIterable, Sendable {
    case dashboard, manage, learn, work, runtime, tools, design, productivity, life, device, research, workspace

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
    public let id: String
    /// Former ids of a renamed feature. A selection request or unsaved-draft marker that still
    /// names an old id resolves to `id`.
    public let aliases: [String]
    public let title: String
    public let icon: AppIcon
    /// The registered group. `ClientFeatureRegistry` replaces it with the catalog's group for a
    /// feature whose id the catalog names, so a registry's features carry their effective group.
    public fileprivate(set) var group: ClientFeatureGroup
    /// Position within its group, the manifest's `order` for a hosted feature; `nil` for a
    /// compiled one. Pages sort by it as the web sidebar does.
    public let order: Int?
    public let refreshesWithConnection: Bool
    private let localizedTitle: LocalizedStringResource?
    /// Wording from a locale-keyed runtime source (a hosted feature's manifest titles) rather
    /// than the string catalog; `title(locale:)` resolves through it.
    private let titleResolver: ((Locale) -> String)?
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
        order = nil
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    /// A feature registered at runtime whose title comes from `title(locale)`, so the shell shows
    /// it in the app's language like a catalog-titled feature; `order` is its manifest order.
    init(id: String, title: @escaping (Locale) -> String, icon: AppIcon,
         group: ClientFeatureGroup, order: Int? = nil, refreshesWithConnection: Bool,
         content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        aliases = []
        self.title = title(.current)
        localizedTitle = nil
        titleResolver = title
        self.icon = icon
        self.group = group
        self.order = order
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    public func title(locale: Locale) -> String {
        if let titleResolver { return titleResolver(locale) }
        guard var resource = localizedTitle else { return title }
        resource.locale = locale
        return String(localized: resource)
    }
}

public enum ClientFeatureRegistrationError: Error, Equatable {
    case emptyID
    case duplicateID(String)
    /// An alias names a registered id or another alias.
    case aliasCollision(String)
}

/// Validate the complete host assembly before handing identities to SwiftUI or the dirty guard.
/// The registry is the single owner of a feature's effective navigation group: the catalog's
/// group for a catalog id, otherwise the registered group.
@MainActor
public struct ClientFeatureRegistry {
    /// Registered features in registration order, each with its effective group. Navigation
    /// order within a group comes from `features(in:)`.
    public let features: [ClientFeature]
    /// Former id → current id, across every registered feature.
    public let aliases: [String: String]
    /// The product's catalog, which owns the group and order of every id it names.
    public let catalog: ClientFeatureCatalog

    public init(features: [ClientFeature], catalog: ClientFeatureCatalog) throws {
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
        self.features = features.map { feature in
            var resolved = feature
            resolved.group = Self.effectiveGroup(of: feature, in: catalog)
            return resolved
        }
        self.aliases = aliases
        self.catalog = catalog
    }

    /// The catalog's group when `catalog` names `feature.id`, otherwise the registered group.
    public static func effectiveGroup(of feature: ClientFeature, in catalog: ClientFeatureCatalog) -> ClientFeatureGroup {
        catalog.group(of: feature.id) ?? feature.group
    }

    /// The feature selected when the workspace opens: the first registered one, independent of
    /// navigation group order.
    public var initialSelection: String? { features.first?.id }

    /// Groups with at least one feature, in navigation order (`workspace` last). An empty group
    /// is not shown.
    public var groups: [ClientFeatureGroup] {
        ClientFeatureGroup.allCases.filter { group in features.contains { $0.group == group } }
    }

    /// The registered id for `id` or one of its aliases; `nil` when neither is registered.
    public func canonicalID(for id: String) -> String? {
        if features.contains(where: { $0.id == id }) { return id }
        return aliases[id]
    }

    /// A group's features in navigation order, owned here rather than by `features`, which keeps
    /// registration order: catalog ids in catalog (depth-first) order, then the other features
    /// (built-ins and hosted features) in registration order.
    /// A group's features: those the catalog names, in catalog order, then the rest by their
    /// `order` (the manifest's, as the web sidebar sorts them) with registration order for ties
    /// and for features without one (they come last).
    public func features(in group: ClientFeatureGroup) -> [ClientFeature] {
        let members = features.filter { $0.group == group }
        let named = members.compactMap { feature in catalog.position(of: feature.id).map { ($0, feature) } }
            .sorted { $0.0 < $1.0 }.map(\.1)
        let rest = members.filter { catalog.position(of: $0.id) == nil }.enumerated()
            .sorted { ($0.element.order ?? .max, $0.offset) < ($1.element.order ?? .max, $1.offset) }
            .map(\.element)
        return named + rest
    }

    private static func isBlank(_ id: String) -> Bool {
        id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }
}
