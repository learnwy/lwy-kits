import Foundation
import LwyDesign
import LwyI18n
import LwyTestStrings
import LwyUI
@testable import LwyWorkspace
import SwiftUI
import Testing

@Suite("Feature assembly and localization")
@MainActor
struct ClientFeatureTests {
    init() { TestStrings.register() }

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

    @Test("Legacy registrations stay in the workspace group and boundary features can opt into Learn")
    func learnGroup() throws {
        let workspace = ClientFeature(id: "fixture-legacy", title: "Legacy", systemImage: "clock") { _ in
            AnyView(EmptyView())
        }
        let learn = ClientFeature(id: "performance-course", title: "Performance Course",
                                  systemImage: "books.vertical", group: .learn,
                                  refreshesWithConnection: false) { _ in AnyView(EmptyView()) }
        let registry = try ClientFeatureRegistry(features: [workspace, learn, tool("utilities/color")])

        #expect(ClientFeatureGroup.allCases == [.manage, .learn, .work, .runtime, .tools, .device, .research,
                                                .workspace])
        #expect(registry.features(in: .workspace).map(\.id) == ["fixture-legacy"])
        #expect(registry.features(in: .learn).map(\.id) == ["performance-course"])
        #expect(registry.features(in: .tools).map(\.id) == ["utilities/color"])
        #expect(learn.icon == nil)
        #expect(learn.systemImage == "books.vertical")
        #expect(!learn.refreshesWithConnection)
        #expect(L.string("workspace.learn", locale: Locale(identifier: "en")) == "Learn")
        #expect(L.string("workspace.learn", locale: Locale(identifier: "zh-Hans")) == "学习")
    }

    @Test("A catalog id takes the catalog's group whatever it registers; other ids keep their own")
    func catalogResolvesGroup() throws {
        func feature(_ id: String, _ group: ClientFeatureGroup = .workspace) -> ClientFeature {
            ClientFeature(id: id, title: id, systemImage: "star", group: group) { _ in AnyView(EmptyView()) }
        }
        let registry = try ClientFeatureRegistry(features: [
            feature("history"), feature("lwy", .tools), feature("entities/skill"), feature("reports"),
            feature("utilities/json", .learn), feature("canteen", .work), feature("legacy"),
        ])
        #expect(registry.features.map(\.group) == [.device, .manage, .manage, .work, .tools, .work, .workspace])
        #expect(registry.features(in: .device).map(\.id) == ["history"])
        #expect(registry.features(in: .workspace).map(\.id) == ["legacy"])
        // The registration itself keeps the value the host passed.
        #expect(feature("history").group == .workspace)
        #expect(ClientFeatureRegistry.effectiveGroup(of: feature("history"), in: .fixture) == .device)
        #expect(ClientFeatureRegistry.effectiveGroup(of: feature("history"), in: .empty) == .workspace)
        // Without a catalog every feature keeps its registered group and registration order.
        let uncataloged = try ClientFeatureRegistry(features: [feature("utilities/json", .learn), feature("lwy", .learn)],
                                                    catalog: .empty)
        #expect(uncataloged.features(in: .learn).map(\.id) == ["utilities/json", "lwy"])
    }

    @Test("Groups render in navigation order, workspace last and only when non-empty")
    func groupOrder() throws {
        func feature(_ id: String, _ group: ClientFeatureGroup = .workspace) -> ClientFeature {
            ClientFeature(id: id, title: id, systemImage: "star", group: group) { _ in AnyView(EmptyView()) }
        }
        let legacy = try ClientFeatureRegistry(features: [
            feature("legacy"), feature("history"), feature("fixture-runtime", .runtime), feature("lwy"),
        ])
        #expect(legacy.groups == [.manage, .runtime, .device, .workspace])
        #expect(legacy.initialSelection == "legacy")

        let catalogOnly = try ClientFeatureRegistry(features: [feature("history"), feature("utilities/json")])
        #expect(catalogOnly.groups == [.tools, .device])
        #expect(catalogOnly.initialSelection == "history")
        #expect(try ClientFeatureRegistry(features: []).initialSelection == nil)
    }

    @Test("Within a group, catalog features follow catalog order whatever their registration order")
    func catalogOrderWithinGroup() throws {
        func feature(_ id: String) -> ClientFeature {
            ClientFeature(id: id, title: id, systemImage: "star") { _ in AnyView(EmptyView()) }
        }
        let registry = try ClientFeatureRegistry(features: [
            feature("settings"), feature("entities/agent"), feature("utilities/text"), feature("history"),
            feature("entities/skill"), feature("lwy"), feature("utilities/color"), feature("messages"),
            feature("menu-bar-manager"), feature("reports"), feature("entities/rule"),
        ])
        #expect(registry.features(in: .manage).map(\.id) == ["lwy", "entities/skill", "entities/rule", "entities/agent"])
        #expect(registry.features(in: .work).map(\.id) == ["reports", "messages"])
        #expect(registry.features(in: .tools).map(\.id) == ["utilities/color", "utilities/text"])
        #expect(registry.features(in: .device).map(\.id) == ["history", "menu-bar-manager", "settings"])
        // The stored features and the initial selection keep registration order.
        #expect(registry.features.first?.id == "settings")
        #expect(registry.initialSelection == "settings")
    }

    @Test("Boundary features follow the catalog features of their group in registration order")
    func boundaryFeaturesAfterCatalog() throws {
        func feature(_ id: String, _ group: ClientFeatureGroup) -> ClientFeature {
            ClientFeature(id: id, title: id, systemImage: "star", group: group) { _ in AnyView(EmptyView()) }
        }
        let registry = try ClientFeatureRegistry(features: [
            feature("lynx-performance", .learn), feature("canteen", .work), feature("performance-course", .learn),
            feature("algorithm-lab", .tools), feature("zz-boundary", .work), feature("reports", .workspace),
            feature("atlas", .workspace),
        ])
        #expect(registry.features(in: .learn).map(\.id)
            == ["atlas", "algorithm-lab", "lynx-performance", "performance-course"])
        #expect(registry.features(in: .work).map(\.id) == ["reports", "canteen", "zz-boundary"])
    }

    @Test("Navigation groups follow the catalog before the legacy workspace group")
    func catalogGroups() throws {
        #expect(ClientFeatureGroup.allCases == [.manage, .learn, .work, .runtime, .tools, .device, .research,
                                                .workspace])
        // A manifest naming the newest catalog group lands in it, not in `workspace`.
        #expect(ClientFeatureGroup(rawValue: "research") == .research)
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

    @Test("The shell's own registrations navigate in Device and Tools, never the legacy workspace group")
    func shellFeatureGroups() throws {
        let settings = ShellFeatures.settings { _ in AnyView(EmptyView()) }
        let registry = try ClientFeatureRegistry(features: [settings] + ShellFeatures.tools(drafts: UtilitiesDrafts()),
                                                 catalog: .empty)
        #expect(settings.group == .device)
        #expect(registry.features(in: .device).map(\.id) == [ShellFeatures.settingsID])
        #expect(registry.features(in: .workspace).isEmpty)
        #expect(!registry.groups.contains(.workspace))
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
