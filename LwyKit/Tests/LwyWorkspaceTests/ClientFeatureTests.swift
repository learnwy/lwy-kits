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
        let registry = try ClientFeatureRegistry(features: [external, tool("utilities/color"), tool("utilities/json")])
        #expect(registry.features(in: .tools).map(\.id) == ["utilities/color", "utilities/json"])
        #expect(registry.features(in: .workspace).map(\.id) == ["fixture"])
        #expect(registry.features[1].title(locale: Locale(identifier: "en")) == "Tools")
        #expect(registry.features[1].title(locale: Locale(identifier: "zh-Hans")) == "开发工具")
        #expect(registry.features[1].id == "utilities/color")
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
        let registry = try ClientFeatureRegistry(features: [workspace, learn, tool("utilities/color")])

        #expect(ClientFeatureGroup.allCases == [.workspace, .manage, .learn, .work, .runtime, .tools, .device])
        #expect(registry.features(in: .workspace).map(\.id) == ["history"])
        #expect(registry.features(in: .learn).map(\.id) == ["performance-course"])
        #expect(registry.features(in: .tools).map(\.id) == ["utilities/color"])
        #expect(learn.icon == nil)
        #expect(learn.systemImage == "books.vertical")
        #expect(!learn.refreshesWithConnection)
        #expect(L.string("workspace.learn", locale: Locale(identifier: "en")) == "Learn")
        #expect(L.string("workspace.learn", locale: Locale(identifier: "zh-Hans")) == "学习")
    }

    @Test("Navigation groups follow the catalog after the legacy workspace group")
    func catalogGroups() throws {
        #expect(ClientFeatureGroup.allCases.dropFirst().map(\.rawValue) == CatalogGroup.allCases.map(\.rawValue))
        let manage = ClientFeature(id: "fixture-manage", title: "Manage", systemImage: "gearshape",
                                   group: .manage) { _ in AnyView(EmptyView()) }
        let device = ClientFeature(id: "fixture-device", title: "Device", systemImage: "desktopcomputer",
                                   group: .device) { _ in AnyView(EmptyView()) }
        let registry = try ClientFeatureRegistry(features: [device, manage])
        #expect(registry.features(in: .manage).map(\.id) == ["fixture-manage"])
        #expect(registry.features(in: .device).map(\.id) == ["fixture-device"])
        let en = Locale(identifier: "en"), zh = Locale(identifier: "zh-Hans")
        #expect(L.string("workspace.manage", locale: en) == "Manage")
        #expect(L.string("workspace.manage", locale: zh) == "管理")
        #expect(L.string("workspace.work", locale: en) == "Work")
        #expect(L.string("workspace.work", locale: zh) == "工作")
        #expect(L.string("workspace.runtime", locale: en) == "Runtime")
        #expect(L.string("workspace.runtime", locale: zh) == "运行状态")
        #expect(L.string("workspace.device", locale: en) == "Device")
        #expect(L.string("workspace.device", locale: zh) == "设备")
    }

    @Test("Duplicate and blank registrations are rejected before views can share identity or dirty state")
    func invalidRegistrations() {
        #expect(throws: ClientFeatureRegistrationError.duplicateID("utilities/json")) {
            try ClientFeatureRegistry(features: [tool("utilities/json"), tool("utilities/json")])
        }
        #expect(throws: ClientFeatureRegistrationError.emptyID) {
            try ClientFeatureRegistry(features: [tool("  ")])
        }
    }

    private func renamed(_ id: String, aliases: [String]) -> ClientFeature {
        ClientFeature(id: id, aliases: aliases, title: "Fixture", systemImage: "star") { _ in AnyView(EmptyView()) }
    }

    @Test("Aliases resolve to their feature and may not collide with any id or alias")
    func aliases() throws {
        let registry = try ClientFeatureRegistry(features: [
            renamed("entities/skill", aliases: ["manager-skill"]), renamed("history", aliases: []),
        ])
        #expect(registry.aliases == ["manager-skill": "entities/skill"])
        #expect(registry.canonicalID(for: "manager-skill") == "entities/skill")
        #expect(registry.canonicalID(for: "entities/skill") == "entities/skill")
        #expect(registry.canonicalID(for: "unknown") == nil)

        #expect(throws: ClientFeatureRegistrationError.aliasCollision("history")) {
            try ClientFeatureRegistry(features: [renamed("history", aliases: []),
                                                 renamed("reports", aliases: ["history"])])
        }
        #expect(throws: ClientFeatureRegistrationError.aliasCollision("history")) {
            try ClientFeatureRegistry(features: [renamed("reports", aliases: ["history"]),
                                                 renamed("history", aliases: [])])
        }
        #expect(throws: ClientFeatureRegistrationError.aliasCollision("old")) {
            try ClientFeatureRegistry(features: [renamed("a", aliases: ["old"]), renamed("b", aliases: ["old"])])
        }
        #expect(throws: ClientFeatureRegistrationError.aliasCollision("a")) {
            try ClientFeatureRegistry(features: [renamed("a", aliases: ["a"])])
        }
        #expect(throws: ClientFeatureRegistrationError.emptyID) {
            try ClientFeatureRegistry(features: [renamed("a", aliases: [" "])])
        }
    }
}
