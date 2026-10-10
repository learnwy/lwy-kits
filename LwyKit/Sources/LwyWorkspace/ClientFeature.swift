import SwiftUI
import LwyDesign

/// Navigation groups are structural; each tool remains an independently addressable feature.
/// The catalog's groups (`CatalogGroup`) follow in catalog order; `workspace` stays first as the
/// compatibility group for legacy string registrations.
public enum ClientFeatureGroup: String, CaseIterable, Sendable {
    case workspace, manage, learn, work, runtime, tools, device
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
    public let group: ClientFeatureGroup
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
@MainActor
public struct ClientFeatureRegistry {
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
        self.features = features
        self.aliases = aliases
    }

    /// The registered id for `id` or one of its aliases; `nil` when neither is registered.
    public func canonicalID(for id: String) -> String? {
        if features.contains(where: { $0.id == id }) { return id }
        return aliases[id]
    }

    public func features(in group: ClientFeatureGroup) -> [ClientFeature] {
        features.filter { $0.group == group }
    }

    private static func isBlank(_ id: String) -> Bool {
        id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }
}
