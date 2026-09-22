import Foundation
import SwiftUI
import Testing
import LwyDesign
import LwyI18n
@testable import LwyWorkspace

@Suite("Feature assembly and localization")
@MainActor
struct ClientFeatureTests {
    private func tool(_ id: String) -> ClientFeature {
        ClientFeature(id: id, title: L.key("workspace.tools"), icon: .tools, group: .tools,
                      refreshesWithConnection: false) { _ in AnyView(Text(verbatim: "fixture")) }
    }

    @Test("Tools have individual identities in the Tools group and locale-independent registration")
    func hierarchy() throws {
        let external = ClientFeature(id: "fixture", title: "Fixture", systemImage: "star") { _ in
            AnyView(EmptyView())
        }
        let registry = try ClientFeatureRegistry(features: [external, tool("tools.color"), tool("tools.json")])
        #expect(registry.features(in: .tools).map(\.id) == ["tools.color", "tools.json"])
        #expect(registry.features(in: .workspace).map(\.id) == ["fixture"])
        #expect(registry.features[1].title(locale: Locale(identifier: "en")) == "Tools")
        #expect(registry.features[1].title(locale: Locale(identifier: "zh-Hans")) == "工具")
        #expect(registry.features[1].id == "tools.color")
        #expect(registry.features[1].icon == .tools)
        #expect(!registry.features[1].refreshesWithConnection)
        #expect(registry.features[0].title(locale: Locale(identifier: "zh-Hans")) == "Fixture")
    }

    @Test("Duplicate and blank registrations are rejected before views can share identity or dirty state")
    func invalidRegistrations() {
        #expect(throws: ClientFeatureRegistrationError.duplicateID("tools.json")) {
            try ClientFeatureRegistry(features: [tool("tools.json"), tool("tools.json")])
        }
        #expect(throws: ClientFeatureRegistrationError.emptyID) {
            try ClientFeatureRegistry(features: [tool("  ")])
        }
    }
}
