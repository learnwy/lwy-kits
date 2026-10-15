import LwyDesign
import LwyI18n
import SwiftUI

/// A view factory for one registered feature.
public typealias ClientFeatureContent = @MainActor (ClientSession) -> AnyView

/// The feature every product's shell has: settings. A product's scene registers it beside its
/// own built-ins (lwy adds history, the menu bar manager, and Mac status) and its host's
/// features; the developer tools are a hosted web extension (lwy arch/21).
@MainActor
public enum ShellFeatures {
    /// The settings feature's id; the workspace selects it to show the connection form when the
    /// product places that form there (``ClientConnectionPlacement/settingsFeature``).
    public static let settingsID = "settings"

    /// The settings feature, with the product's view and title. It belongs to the Device group:
    /// it configures this client.
    public static func settings(title: LocalizedStringResource = L.key(.settingsTitle),
                                content: @escaping ClientFeatureContent) -> ClientFeature {
        ClientFeature(id: settingsID, title: title, icon: .settings, group: .device,
                      refreshesWithConnection: false, content: content)
    }
}
