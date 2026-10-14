#if os(macOS)
import AppKit
@testable import LwyUI
@testable import LwyWorkspace
import Observation
import SwiftUI
import Testing

@Suite("External workspace navigation", .serialized)
@MainActor
struct WorkspaceNavigationRequestTests {
    @Test("A pending Settings request is honored when the main window opens")
    func opensSettingsFromClosedWindow() async throws {
        let (request, probe, window) = makeWindow(dirty: false, initialRequest: "settings")
        defer { window.close() }

        try await settle { probe.settingsAppearances > 0 }

        #expect(request.feature == nil)
        #expect(probe.settingsAppearances == 1)
    }

    @Test("A Settings request selects its main-window feature")
    func opensSettings() async throws {
        let (request, probe, window) = makeWindow(dirty: false)
        defer { window.close() }

        request.feature = "settings"
        try await settle { probe.settingsAppearances > 0 }

        #expect(request.feature == nil)
        #expect(probe.settingsAppearances == 1)
    }

    @Test("A Settings request preserves an unsaved editor until discard")
    func protectsDraft() async throws {
        let (request, probe, window) = makeWindow(dirty: true)
        defer { window.close() }

        request.feature = "settings"
        try await settle { request.feature == nil }

        #expect(request.feature == nil)
        #expect(probe.settingsAppearances == 0)
        #expect(probe.session?.hasUnsavedChanges(for: "editor") == true)
    }

    @Test("A request naming a renamed feature's old id opens it with the scene's tool drafts")
    func aliasRequestRetainsToolDrafts() async throws {
        let request = Request()
        let probe = Probe()
        let drafts = UtilitiesDrafts()
        drafts.json.source = #"{"synthetic":true}"#
        let features = [
            ClientFeature(id: "history", title: "History", systemImage: "clock") { _ in AnyView(Text("History")) },
            ClientFeature(id: "utilities/json", aliases: ["tools.json"], title: DeveloperTool.json.title,
                          icon: DeveloperTool.json.icon, group: .tools, refreshesWithConnection: false) { _ in
                AnyView(UtilityToolView(tool: .json, drafts: drafts).onAppear { probe.toolAppearances += 1 })
            },
        ]
        let window = host(features: features, request: request)
        defer { window.close() }

        request.feature = "tools.json"
        try await settle { probe.toolAppearances > 0 }

        #expect(request.feature == nil)
        #expect(probe.toolAppearances == 1)
        #expect(drafts.json.source == #"{"synthetic":true}"#)
    }

    @Test("An editor still reporting its old id keeps its unsaved draft guarded after the rename")
    func renamedEditorDraftIsGuarded() async throws {
        let request = Request()
        let probe = Probe()
        let features = [
            ClientFeature(id: "entities/skill", aliases: ["manager-skill"], title: "Skills",
                          systemImage: "sparkles") { session in
                AnyView(Text("Editor").onAppear {
                    probe.session = session
                    session.setUnsavedChanges(true, for: "manager-skill")
                })
            },
            ClientFeature(id: "settings", title: "Settings", systemImage: "gearshape") { _ in
                AnyView(Text("Settings").onAppear { probe.settingsAppearances += 1 })
            },
        ]
        let window = host(features: features, request: request)
        defer { window.close() }
        try await settle { probe.session != nil }

        request.feature = "settings"
        try await settle { request.feature == nil }

        #expect(probe.settingsAppearances == 0)
        #expect(probe.session?.hasUnsavedChanges(for: "entities/skill") == true)
    }

    /// Lets SwiftUI apply a change: polls `condition` for up to two seconds instead of a fixed
    /// delay, which a loaded machine overruns. The caller's expectations still decide the result.
    private func settle(_ condition: () -> Bool) async throws {
        for _ in 0 ..< 200 {
            if condition() { return }
            try await Task.sleep(for: .milliseconds(10))
        }
    }

    private func host(features: [ClientFeature], request: Request) -> NSWindow {
        let selection = Binding<String?>(get: { request.feature }, set: { request.feature = $0 })
        let host = NSHostingView(rootView: ClientWorkspaceView(features: features, requestedFeature: selection))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 750),
                              styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        host.layoutSubtreeIfNeeded()
        return window
    }

    private func makeWindow(dirty: Bool, initialRequest: String? = nil) -> (Request, Probe, NSWindow) {
        let request = Request()
        request.feature = initialRequest
        let probe = Probe()
        let features = [
            ClientFeature(id: "editor", title: "Editor", systemImage: "pencil") { session in
                AnyView(Text("Editor").onAppear {
                    probe.session = session
                    session.setUnsavedChanges(dirty, for: "editor")
                })
            },
            ClientFeature(id: "settings", title: "Settings", systemImage: "gearshape") { _ in
                AnyView(Text("Settings").onAppear { probe.settingsAppearances += 1 })
            },
        ]
        let selection = Binding<String?>(get: { request.feature }, set: { request.feature = $0 })
        let host = NSHostingView(rootView: ClientWorkspaceView(features: features,
                                                               requestedFeature: selection))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 750),
                              styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        host.layoutSubtreeIfNeeded()
        return (request, probe, window)
    }
}

@MainActor @Observable private final class Request {
    var feature: String?
}

@MainActor private final class Probe {
    var session: ClientSession?
    var settingsAppearances = 0
    var toolAppearances = 0
}
#endif
