import SwiftUI
import LwyDesign

/// Navigation groups are structural; each tool remains an independently addressable feature.
/// The catalog's groups (`CatalogGroup`) come first, in catalog order, which is also navigation
/// order; `workspace` is last, the compatibility group for legacy string registrations.
public enum ClientFeatureGroup: String, CaseIterable, Sendable {
    case manage, learn, work, runtime, tools, device, workspace

    /// The navigation group of a catalog group. Exhaustive, so a new catalog group fails to
    /// compile until it has a navigation group.
    public init(_ group: CatalogGroup) {
        self = switch group {
        case .manage: .manage
        case .learn: .learn
        case .work: .work
        case .runtime: .runtime
        case .tools: .tools
        case .device: .device
        }
    }
}

/// The host registers feature views; the shared shell never imports their implementations.
@MainActor
public struct ClientFeature: Identifiable {
    public let id: String
    /// Former ids of a renamed feature. A selection request or unsaved-draft marker that still
    /// names an old id resolves to `id`.
    public let aliases: [String]
    public let title: String
    public let systemImage: String
    public let icon: AppIcon?
    /// The registered group. `ClientFeatureRegistry` replaces it with the catalog's group for a
    /// feature whose id the catalog names, so a registry's features carry their effective group.
    public fileprivate(set) var group: ClientFeatureGroup
    public let refreshesWithConnection: Bool
    private let localizedTitle: LocalizedStringResource?
    let content: @MainActor (ClientSession) -> AnyView

    /// Compatibility boundary for externally supplied symbols and localized titles.
    public init(id: String, aliases: [String] = [], title: String, systemImage: String,
                group: ClientFeatureGroup = .workspace,
                refreshesWithConnection: Bool = true,
                content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        self.aliases = aliases
        self.title = title
        self.systemImage = systemImage
        self.icon = nil
        self.group = group
        self.localizedTitle = nil
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    public init(id: String, aliases: [String] = [], title: LocalizedStringResource, icon: AppIcon,
                group: ClientFeatureGroup = .workspace,
                refreshesWithConnection: Bool = true,
                content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        self.aliases = aliases
        self.title = String(localized: title)
        self.localizedTitle = title
        self.icon = icon
        self.systemImage = icon.systemImage
        self.group = group
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    public func title(locale: Locale) -> String {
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

    public init(features: [ClientFeature]) throws {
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
            resolved.group = Self.effectiveGroup(of: feature)
            return resolved
        }
        self.aliases = aliases
    }

    /// The catalog's group when the catalog names `feature.id`, otherwise the registered group.
    public static func effectiveGroup(of feature: ClientFeature) -> ClientFeatureGroup {
        FeatureCatalog.feature(id: feature.id).map { ClientFeatureGroup($0.group) } ?? feature.group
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
    /// (boundary and legacy registrations) in registration order.
    public func features(in group: ClientFeatureGroup) -> [ClientFeature] {
        let members = features.filter { $0.group == group }
        let catalog = members.compactMap { feature in Self.catalogOrder[feature.id].map { ($0, feature) } }
            .sorted { $0.0 < $1.0 }.map(\.1)
        return catalog + members.filter { Self.catalogOrder[$0.id] == nil }
    }

    /// Catalog id → position in `FeatureCatalog.features`.
    private static let catalogOrder: [String: Int] = Dictionary(
        uniqueKeysWithValues: FeatureCatalog.features.enumerated().map { ($0.element.id, $0.offset) })

    private static func isBlank(_ id: String) -> Bool {
        id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }
}
