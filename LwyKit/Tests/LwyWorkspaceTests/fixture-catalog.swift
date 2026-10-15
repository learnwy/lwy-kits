import LwyDaemon
import LwyWorkspace
import SwiftUI

extension ExtensionFeatureEntry {
    /// A service-backed online feature with the fields a test does not look at defaulted.
    static func fixture(id: String, menu: String, path: String, group: String,
                        titles: [String: String]? = nil) -> ExtensionFeatureEntry {
        ExtensionFeatureEntry(id: id, menu: menu, path: path, group: group, order: 0, needs: "daemon", ui: .service,
                              offline: false, titles: titles)
    }
}

/// A synthetic product catalog for the shell's tests: ids and groups in the order a product
/// catalog would list them (it mirrors the shape of lwy's, which lwy's own tests cover).
extension ClientFeatureCatalog {
    static let fixture = ClientFeatureCatalog(([
        ("lwy", .manage), ("entities", .manage), ("entities/skill", .manage), ("entities/rule", .manage),
        ("entities/agent", .manage), ("models", .manage), ("tools", .manage),
        ("learn", .learn), ("atlas", .learn), ("algorithm-lab", .learn),
        ("reports", .work), ("messages", .work), ("req", .work),
        ("overview", .runtime), ("events", .runtime), ("cron", .runtime), ("install", .runtime),
        ("utilities", .tools), ("utilities/color", .tools), ("utilities/json", .tools),
        ("utilities/date", .tools), ("utilities/base64", .tools), ("utilities/url", .tools),
        ("utilities/jwt", .tools), ("utilities/hash", .tools), ("utilities/uuid", .tools),
        ("utilities/number", .tools), ("utilities/text", .tools),
        ("history", .device), ("menu-bar-manager", .device), ("mac-status", .device), ("settings", .device),
    ] as [(String, ClientFeatureGroup)]).map { ClientFeatureCatalog.Entry(id: $0.0, group: $0.1) })
}

@MainActor
extension ClientFeature {
    /// A synthetic feature titled with `title` (its id by default), in `group` (the fallback group
    /// by default), with an empty page unless the test passes one.
    static func fixture(_ id: String, aliases: [String] = [], title: String? = nil,
                        group: ClientFeatureGroup = .workspace,
                        content: @escaping @MainActor (ClientSession) -> AnyView = { _ in AnyView(EmptyView()) })
        -> ClientFeature {
        ClientFeature(id: id, aliases: aliases, title: LocalizedStringResource(stringLiteral: title ?? id),
                      icon: .feature, group: group, content: content)
    }
}

@MainActor
extension ClientFeatureRegistry {
    /// A registry over the fixture catalog.
    init(features: [ClientFeature]) throws {
        try self.init(features: features, catalog: .fixture)
    }
}

@MainActor
extension ClientWorkspaceView {
    /// A workspace over the fixture catalog.
    init(features: [ClientFeature], requestedFeature: Binding<String?> = .constant(nil)) {
        self.init(features: features, catalog: .fixture, requestedFeature: requestedFeature)
    }
}
