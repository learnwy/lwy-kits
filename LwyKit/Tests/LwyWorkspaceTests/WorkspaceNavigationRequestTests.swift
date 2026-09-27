#if os(macOS)
import AppKit
import Observation
import SwiftUI
import Testing
@testable import LwyWorkspace

@Suite("External workspace navigation", .serialized)
@MainActor
struct WorkspaceNavigationRequestTests {
    @Test("A pending Settings request is honored when the main window opens")
    func opensSettingsFromClosedWindow() async throws {
        let (request, probe, window) = makeWindow(dirty: false, initialRequest: "settings")
        defer { window.close() }

        try await Task.sleep(for: .milliseconds(100))

        #expect(request.feature == nil)
        #expect(probe.settingsAppearances == 1)
    }

    @Test("A Settings request selects its main-window feature")
    func opensSettings() async throws {
        let (request, probe, window) = makeWindow(dirty: false)
        defer { window.close() }

        request.feature = "settings"
        try await Task.sleep(for: .milliseconds(100))

        #expect(request.feature == nil)
        #expect(probe.settingsAppearances == 1)
    }

    @Test("A Settings request preserves an unsaved editor until discard")
    func protectsDraft() async throws {
        let (request, probe, window) = makeWindow(dirty: true)
        defer { window.close() }

        request.feature = "settings"
        try await Task.sleep(for: .milliseconds(100))

        #expect(request.feature == nil)
        #expect(probe.settingsAppearances == 0)
        #expect(probe.session?.hasUnsavedChanges(for: "editor") == true)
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
            }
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
}
#endif
