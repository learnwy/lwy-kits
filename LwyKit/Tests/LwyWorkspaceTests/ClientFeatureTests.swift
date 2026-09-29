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

    @Test("Learn is the middle group and legacy registrations can opt in without changing existing callers")
    func learnGroup() throws {
        let workspace = ClientFeature(id: "history", title: "History", systemImage: "clock") { _ in
            AnyView(EmptyView())
        }
        let learn = ClientFeature(id: "performance-course", title: "Performance Course",
                                  systemImage: "books.vertical", group: .learn,
                                  refreshesWithConnection: false) { _ in AnyView(EmptyView()) }
        let registry = try ClientFeatureRegistry(features: [workspace, learn, tool("tools.color")])

        #expect(ClientFeatureGroup.allCases == [.workspace, .learn, .tools])
        #expect(registry.features(in: .workspace).map(\.id) == ["history"])
        #expect(registry.features(in: .learn).map(\.id) == ["performance-course"])
        #expect(registry.features(in: .tools).map(\.id) == ["tools.color"])
        #expect(learn.icon == nil)
        #expect(learn.systemImage == "books.vertical")
        #expect(!learn.refreshesWithConnection)
        #expect(L.string("workspace.learn", locale: Locale(identifier: "en")) == "Learn")
        #expect(L.string("workspace.learn", locale: Locale(identifier: "zh-Hans")) == "学习")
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
