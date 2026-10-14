import LwyDesign
import LwyI18n
import LwyUI
import SwiftUI

/// A view factory for one registered feature.
public typealias ClientFeatureContent = @MainActor (ClientSession) -> AnyView

/// The features every product's shell has: settings and the developer tools. A product's scene
/// registers these beside its own built-ins (lwy adds history, the menu bar manager, and Mac
/// status) and its host's features.
@MainActor
public enum ShellFeatures {
    /// The settings feature's id; the workspace selects it to show the connection form when the
    /// product places that form there (``ClientConnectionPlacement/settingsFeature``).
    public static let settingsID = "settings"

    /// The settings feature, with the product's view and title. It belongs to the Device group:
    /// it configures this client, so nothing the shell registers lands in the legacy `workspace`
    /// catch-all.
    public static func settings(title: LocalizedStringResource = L.key("settings.title"),
                                content: @escaping ClientFeatureContent) -> ClientFeature {
        ClientFeature(id: settingsID, title: title, icon: .settings, group: .device,
                      refreshesWithConnection: false, content: content)
    }

    /// One feature per developer tool, sharing the scene's drafts. `tools.<tool>` was the id
    /// before the catalog; it stays an alias.
    public static func tools(drafts: UtilitiesDrafts) -> [ClientFeature] {
        DeveloperTool.allCases.map { tool in
            ClientFeature(id: "utilities/\(tool.id)", aliases: ["tools.\(tool.id)"], title: tool.title,
                          icon: tool.icon, group: .tools, refreshesWithConnection: false) { _ in
                AnyView(UtilityToolView(tool: tool, drafts: drafts))
            }
        }
    }
}
