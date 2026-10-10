import LwyDesign
import LwyI18n
import LwyUI
import SwiftUI

/// A view factory for one registered feature.
typealias ClientFeatureContent = @MainActor (ClientSession) -> AnyView

/// The features each public scene registers itself, ahead of the host's features. Both
/// platforms' assemblies compile everywhere so the catalog parity tests can read them; the
/// scenes supply the platform views.
@MainActor
public enum ShellFeatures {
    static func mac(history: @escaping ClientFeatureContent,
                    menuBarManager: @escaping ClientFeatureContent,
                    settings: @escaping ClientFeatureContent,
                    drafts: UtilitiesDrafts) -> [ClientFeature] {
        [
            ClientFeature(id: "history", title: L.key("workspace.history"), icon: .clipboard, content: history),
            ClientFeature(id: "menu-bar-manager", title: L.key("menuBarManager.title"),
                          icon: .menuBar, refreshesWithConnection: false, content: menuBarManager),
            ClientFeature(id: "settings", title: L.key("settings.title"), icon: .settings,
                          refreshesWithConnection: false, content: settings),
        ] + tools(drafts: drafts)
    }

    static func iOS(history: @escaping ClientFeatureContent,
                    macStatus: @escaping ClientFeatureContent,
                    settings: @escaping ClientFeatureContent,
                    drafts: UtilitiesDrafts) -> [ClientFeature] {
        [
            ClientFeature(id: "history", title: L.key("workspace.history"), icon: .clipboard, content: history),
            ClientFeature(id: "mac-status", title: L.key("macStatus.title"), icon: .network, content: macStatus),
            ClientFeature(id: "settings", title: L.key("menu.settings"), icon: .settings,
                          refreshesWithConnection: false, content: settings),
        ] + tools(drafts: drafts)
    }

    /// The ids the public scene registers itself on `platform`, in navigation order. A composed
    /// host's parity test unions these with its own registrations.
    public static func registeredIDs(on platform: CatalogClient) -> [String] {
        let none: ClientFeatureContent = { _ in AnyView(EmptyView()) }
        let drafts = UtilitiesDrafts()
        let features: [ClientFeature] = switch platform {
        case .mac: mac(history: none, menuBarManager: none, settings: none, drafts: drafts)
        case .ios: iOS(history: none, macStatus: none, settings: none, drafts: drafts)
        case .web: []
        }
        return features.map(\.id)
    }

    /// One feature per developer tool, sharing the scene's drafts. `tools.<tool>` was the id
    /// before the catalog; it stays an alias.
    private static func tools(drafts: UtilitiesDrafts) -> [ClientFeature] {
        DeveloperTool.allCases.map { tool in
            ClientFeature(id: "utilities/\(tool.id)", aliases: ["tools.\(tool.id)"], title: tool.title,
                          icon: tool.icon, group: .tools, refreshesWithConnection: false) { _ in
                AnyView(UtilityToolView(tool: tool, drafts: drafts))
            }
        }
    }
}

/// Public features a host registers beside its scene's built-ins. The standalone apps register
/// exactly these.
public enum PublicHostFeatures {
    @MainActor
    public static func make() -> [ClientFeature] { [AlgorithmLabFeature.make()] }
}
