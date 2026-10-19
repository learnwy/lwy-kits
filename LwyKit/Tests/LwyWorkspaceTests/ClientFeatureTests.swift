import Foundation
import LwyDaemon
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
        let external = ClientFeature.fixture("fixture", title: "Fixture")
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

    @Test("A group this client does not know falls back to workspace; boundary features can opt into Learn")
    func learnGroup() throws {
        let unknown = ClientFeature.fixture("fixture-unknown")
        let learn = ClientFeature(id: "performance-course", title: "Performance Course", icon: .learn, group: .learn,
                                  refreshesWithConnection: false) { _ in AnyView(EmptyView()) }
        let registry = try ClientFeatureRegistry(features: [unknown, learn, tool("utilities/color")])

        #expect(registry.features(in: .workspace).map(\.id) == ["fixture-unknown"])
        #expect(registry.features(in: .learn).map(\.id) == ["performance-course"])
        #expect(registry.features(in: .tools).map(\.id) == ["utilities/color"])
        #expect(learn.icon == .learn)
        #expect(learn.systemImage == "books.vertical")
        #expect(!learn.refreshesWithConnection)
        #expect(L.string("workspace.learn", locale: Locale(identifier: "en")) == "Learn")
        #expect(L.string("workspace.learn", locale: Locale(identifier: "zh-Hans")) == "学习")
    }

    @Test("A manifest's wire icon name resolves to the vocabulary's icon, else the fallback")
    func runtimeIcon() {
        #expect(AppIcon(wireName: "learn") == .learn)
        #expect(AppIcon(wireName: "menu-bar") == .menuBar)
        #expect(AppIcon(wireName: "no-such-icon") == .feature)
        #expect(AppIcon(wireName: nil) == .feature)
    }

    @Test("A catalog id takes the catalog's group whatever it registers; other ids keep their own")
    func catalogResolvesGroup() throws {
        func feature(_ id: String, _ group: ClientFeatureGroup = .workspace) -> ClientFeature {
            .fixture(id, group: group)
        }
        let registry = try ClientFeatureRegistry(features: [
            feature("history"), feature("lwy", .tools), feature("entities/skill"), feature("reports"),
            feature("utilities/json", .learn), feature("canteen", .work), feature("unknown"),
        ])
        #expect(registry.features.map(\.group) == [.device, .manage, .manage, .work, .tools, .work, .workspace])
        #expect(registry.features(in: .device).map(\.id) == ["history"])
        #expect(registry.features(in: .workspace).map(\.id) == ["unknown"])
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
            .fixture(id, group: group)
        }
        let mixed = try ClientFeatureRegistry(features: [
            feature("unknown"), feature("history"), feature("fixture-runtime", .runtime), feature("lwy"),
        ])
        #expect(mixed.groups == [.manage, .runtime, .device, .workspace])
        #expect(mixed.initialSelection == "unknown")

        let catalogOnly = try ClientFeatureRegistry(features: [feature("history"), feature("utilities/json")])
        #expect(catalogOnly.groups == [.tools, .device])
        #expect(catalogOnly.initialSelection == "history")
        #expect(try ClientFeatureRegistry(features: []).initialSelection == nil)
    }

    @Test("Within a group, catalog features follow catalog order whatever their registration order")
    func catalogOrderWithinGroup() throws {
        let registry = try ClientFeatureRegistry(features: [
            "settings", "entities/agent", "utilities/text", "history", "entities/skill", "lwy",
            "utilities/color", "messages", "menu-bar-manager", "reports", "entities/rule",
        ].map { ClientFeature.fixture($0) })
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
            .fixture(id, group: group)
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

    @Test("Hosted features sort by their manifest order within a group, as the web sidebar does")
    func hostedFeaturesFollowManifestOrder() throws {
        func hosted(_ id: String, _ order: Int?) -> ClientFeature {
            ClientFeature(id: id, title: { _ in id }, icon: .feature, group: .life, order: order,
                          refreshesWithConnection: true, content: { _ in AnyView(EmptyView()) })
        }
        // Registered in the daemon's answer order, not menu order (the Life pages are 300–311).
        let registry = try ClientFeatureRegistry(features: [
            hosted("unit-price", 304), hosted("bill-split", 302), hosted("loan-calc", 300),
            hosted("unordered", nil), hosted("income-tax", 301), hosted("tie-b", 305), hosted("tie-a", 305),
        ])
        #expect(registry.features(in: .life).map(\.id)
            == ["loan-calc", "income-tax", "bill-split", "unit-price", "tie-b", "tie-a", "unordered"])
    }

    @Test("Navigation groups follow the catalog before the fallback workspace group")
    func catalogGroups() throws {
        // The catalog groups are the contract's, in its order, and the fallback comes last.
        #expect(ClientFeatureGroup.allCases.dropLast().map(\.rawValue) == NavGroup.allCases.map(\.rawValue))
        #expect(ClientFeatureGroup.allCases.last == .workspace)
        // A manifest naming the newest catalog group lands in it, not in `workspace`.
        #expect(ClientFeatureGroup(rawValue: "dashboard") == .dashboard)
        #expect(ClientFeatureGroup(NavGroup.dashboard) == .dashboard)
        #expect(ClientFeatureGroup(rawValue: "research") == .research)
        #expect(ClientFeatureGroup(NavGroup.productivity) == .productivity)
        for group in NavGroup.allCases {
            #expect(ClientFeatureGroup(group).rawValue == group.rawValue)
            // groupWording: every contract group has its own heading key and icon.
            #expect(ClientWorkspaceView.titleKey(group).rawValue == "workspace.\(group.rawValue)")
            #expect(ClientWorkspaceView.icons[group] != nil)
        }
        let manage = ClientFeature(id: "fixture-manage", title: "Manage", icon: .settings,
                                   group: .manage) { _ in AnyView(EmptyView()) }
        let device = ClientFeature(id: "fixture-device", title: "Device", icon: .computer,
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

    @Test("The shell's settings navigates in Device, never the fallback workspace group")
    func shellFeatureGroups() throws {
        let settings = ShellFeatures.settings { _ in AnyView(EmptyView()) }
        let registry = try ClientFeatureRegistry(features: [settings], catalog: .empty)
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
        .fixture(id, aliases: aliases, title: "Fixture")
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
