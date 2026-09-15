import SwiftUI

/// The host registers feature views; the shared shell never imports their implementations.
@MainActor
public struct ClientFeature: Identifiable {
    public let id: String
    public let title: String
    public let systemImage: String
    public let refreshesWithConnection: Bool
    let content: @MainActor (ClientSession) -> AnyView

    public init(id: String, title: String, systemImage: String,
                refreshesWithConnection: Bool = true,
                content: @escaping @MainActor (ClientSession) -> AnyView) {
        self.id = id
        self.title = title
        self.systemImage = systemImage
        self.refreshesWithConnection = refreshesWithConnection
        self.content = content
    }
}
