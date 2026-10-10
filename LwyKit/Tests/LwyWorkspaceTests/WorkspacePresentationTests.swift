#if os(macOS)
import AppKit
import Foundation
import SwiftUI
import Testing
import LwyDesign
import LwyI18n
@testable import LwyUI
@testable import LwyWorkspace

/// Renders only synthetic public views; does not assemble a client scene or start capture services.
@Suite("Workspace presentation retains editor identity", .serialized)
@MainActor
struct WorkspacePresentationTests {
    @Test("Layout, language and palette changes retain mounted editor state")
    func presentationChangesRetainDraft() async throws {
        let domain = "lwy.workspace.presentation.test.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: domain))
        defer { defaults.removePersistentDomain(forName: domain) }
        defaults.set("en", forKey: AppLanguage.storageKey)
        defaults.set("light", forKey: ThemeStorage.key)
        let probe = PresentationProbeState()
        let drafts = UtilitiesDrafts()
        let features = [
            ClientFeature(id: "fixture", title: L.key("workspace.history"), icon: .clipboard) { session in
                AnyView(PresentationEditorProbe(probe: probe, session: session))
            }
        ] + DeveloperTool.allCases.map { tool in
            ClientFeature(id: "utilities/\(tool.id)", title: tool.title, icon: tool.icon, group: .tools,
                          refreshesWithConnection: false) { _ in
                AnyView(UtilityToolView(tool: tool, drafts: drafts))
            }
        }
        let host = NSHostingView(rootView: ClientWorkspaceView(features: features)
            .appPresentation().defaultAppStorage(defaults))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1100, height: 780),
                              styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        defer { window.close() }
        host.layoutSubtreeIfNeeded()
        try await Task.sleep(for: .milliseconds(250))
        #expect(probe.mountCount == 1)
        #expect(probe.draft == "synthetic unsaved draft")
        #expect(probe.session?.hasUnsavedChanges(for: "fixture") == true)
        #expect(probe.locale.hasPrefix("en"))
        try render(host, name: "workspace-light")

        defaults.set("focus", forKey: AppLayout.storageKey)
        defaults.set("plum", forKey: AppPalette.storageKey)
        defaults.set("dark", forKey: ThemeStorage.key)
        defaults.set("zh-Hans", forKey: AppLanguage.storageKey)
        try await Task.sleep(for: .milliseconds(250))
        host.layoutSubtreeIfNeeded()
        #expect(probe.mountCount == 1)
        #expect(probe.draft == "synthetic unsaved draft")
        #expect(probe.session?.hasUnsavedChanges(for: "fixture") == true)
        #expect(probe.locale.hasPrefix("zh-Hans"))
        try render(host, name: "focus-dark-zh")

        window.setContentSize(NSSize(width: 390, height: 780))
        defaults.set("workspace", forKey: AppLayout.storageKey)
        try await Task.sleep(for: .milliseconds(200))
        host.layoutSubtreeIfNeeded()
        #expect(probe.mountCount == 1)
        #expect(probe.draft == "synthetic unsaved draft")
        #expect(probe.session?.hasUnsavedChanges(for: "fixture") == true)
        try render(host, name: "compact-dark-zh")
    }

    @Test("Chinese deep JSON renders with retained source and parsed values")
    func renderLocalizedTool() async throws {
        let domain = "lwy.workspace.tool.test.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: domain))
        defer { defaults.removePersistentDomain(forName: domain) }
        defaults.set("zh-Hans", forKey: AppLanguage.storageKey)
        defaults.set("light", forKey: ThemeStorage.key)
        defaults.set("tide", forKey: AppPalette.storageKey)
        let drafts = UtilitiesDrafts()
        drafts.json.source = ##"{"name":"lwy","active":true,"payload":"{\"colors\":[\"#1677ff\",\"hsl(280 40% 55%)\"],\"ready\":true}"}"##
        drafts.json.deep = true
        drafts.json.inspect()
        let features = DeveloperTool.allCases.sorted { $0 == .json && $1 != .json }.map { tool in
            ClientFeature(id: "utilities/\(tool.id)", title: tool.title, icon: tool.icon, group: .tools,
                          refreshesWithConnection: false) { _ in
                AnyView(UtilityToolView(tool: tool, drafts: drafts))
            }
        }
        let host = NSHostingView(rootView: ClientWorkspaceView(features: features)
            .appPresentation().defaultAppStorage(defaults))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1100, height: 1000),
                              styleMask: [.borderless], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        defer { window.close() }
        try await Task.sleep(for: .milliseconds(250))
        host.layoutSubtreeIfNeeded()
        #expect(drafts.json.job.result?.parseCount == 1)
        #expect(!drafts.json.source.isEmpty)
        try render(host, name: "json-tide-zh")
    }

    private func render(_ view: NSView, name: String) throws {
        let bitmap = try #require(view.bitmapImageRepForCachingDisplay(in: view.bounds))
        view.cacheDisplay(in: view.bounds, to: bitmap)
        let data = try #require(bitmap.representation(using: .png, properties: [:]))
        try data.write(to: FileManager.default.temporaryDirectory.appendingPathComponent("lwy-apple-\(name).png"))
    }
}

@MainActor private final class PresentationProbeState {
    var session: ClientSession?
    var mountCount = 0
    var draft = ""
    var locale = ""
}

private struct PresentationEditorProbe: View {
    let probe: PresentationProbeState
    let session: ClientSession
    @State private var draft = ""
    @Environment(\.locale) private var locale
    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text(L.key("workspace.discardTitle")).font(.title2)
            TextField("Synthetic editor", text: $draft).textFieldStyle(.roundedBorder)
            Text(L.key("workspace.discardHint")).foregroundStyle(.secondary)
            Spacer()
        }
        .padding(24)
        .background(PresentationProbeReport(probe: probe, draft: draft, locale: locale.identifier))
        .onAppear {
            probe.session = session
            session.setUnsavedChanges(true, for: "fixture")
            probe.mountCount += 1
            draft = "synthetic unsaved draft"
        }
    }
}

private struct PresentationProbeReport: NSViewRepresentable {
    let probe: PresentationProbeState
    let draft: String
    let locale: String
    func makeNSView(context: Context) -> NSView { NSView() }
    func updateNSView(_ nsView: NSView, context: Context) {
        probe.draft = draft
        probe.locale = locale
    }
}
#endif
