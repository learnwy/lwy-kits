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
    public let title: String
    public let systemImage: String
    public let icon: AppIcon?
    public let group: ClientFeatureGroup
    public let refreshesWithConnection: Bool
    private let localizedTitle: LocalizedStringResource?
    let content: @MainActor (ClientSession) -> AnyView

    /// Compatibility boundary for externally supplied symbols and localized titles.
    public init(id: String, title: String, systemImage: String,
                group: ClientFeatureGroup = .workspace,
                refreshesWithConnection: Bool = true,
                content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        self.title = title
        self.systemImage = systemImage
        self.icon = nil
        self.group = group
        self.localizedTitle = nil
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }

    public init(id: String, title: LocalizedStringResource, icon: AppIcon,
                group: ClientFeatureGroup = .workspace,
                refreshesWithConnection: Bool = true,
                content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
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
}

/// Validate the complete host assembly before handing identities to SwiftUI or the dirty guard.
@MainActor
public struct ClientFeatureRegistry {
    public let features: [ClientFeature]

    public init(features: [ClientFeature]) throws {
        var ids = Set<String>()
        for feature in features {
            guard !feature.id.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                throw ClientFeatureRegistrationError.emptyID
            }
            guard ids.insert(feature.id).inserted else {
                throw ClientFeatureRegistrationError.duplicateID(feature.id)
            }
        }
        self.features = features
    }

    public func features(in group: ClientFeatureGroup) -> [ClientFeature] {
        features.filter { $0.group == group }
    }
}
