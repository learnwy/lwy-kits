import SwiftUI
import LwyI18n

/// Navigation and connection controls are independent of registered business features.
@MainActor
public struct ClientWorkspaceView: View {
    let features: [ClientFeature]
    @State private var session = ClientSession()
    @State private var navigation: ClientNavigation
    @State private var showConnection = false
    @State private var compactColumn: NavigationSplitViewColumn = .sidebar

    public init(features: [ClientFeature]) {
        self.features = features
        #if os(iOS)
        _navigation = State(initialValue: ClientNavigation(selection: nil))
        #else
        _navigation = State(initialValue: ClientNavigation(selection: features.first?.id))
        #endif
    }

    public var body: some View {
        NavigationSplitView(preferredCompactColumn: $compactColumn) {
            List(selection: Binding(get: { navigation.selection }, set: { navigation.select($0, session: session) })) {
                ForEach(features) { feature in
                    Label(feature.title, systemImage: feature.systemImage).tag(feature.id)
                        .accessibilityIdentifier("workspace.feature.\(feature.id)")
                }
            }
            .navigationTitle(Text(verbatim: "lwy"))
            .safeAreaInset(edge: .bottom) {
                Button { showConnection = true } label: {
                    Label { Text(L.key("workspace.connection")) }
                    icon: { Image(systemName: session.connected ? "network" : "network.slash") }
                }
                .buttonStyle(.borderless)
                .padding()
            }
        } detail: {
            if let feature = features.first(where: { $0.id == navigation.selection }) {
                feature.content(session)
                    .id(feature.refreshesWithConnection ? "\(feature.id)-\(session.generation)" : feature.id)
                    .navigationTitle(feature.title)
                    .toolbar {
                        Button { showConnection = true } label: {
                            Label { Text(L.key("workspace.connection")) }
                            icon: { Image(systemName: "network") }
                        }
                    }
            } else {
                ContentUnavailableView {
                    Label { Text(L.key("workspace.selectFeature")) }
                    icon: { Image(systemName: "square.grid.2x2") }
                }
            }
        }
        .sheet(isPresented: $showConnection) {
            ClientConnectionView(session: session)
        }
        .confirmationDialog(Text(L.key("workspace.discardTitle")), isPresented: $navigation.requiresConfirmation,
                            titleVisibility: .visible) {
            Button(role: .destructive) {
                navigation.confirmDiscard(session: session)
            } label: { Text(L.key("workspace.discard")) }
            Button(role: .cancel) { navigation.cancel() } label: { Text(L.key("workspace.keepEditing")) }
        } message: { Text(L.key("workspace.discardHint")) }
    }
}

@MainActor
private struct ClientConnectionView: View {
    @Bindable var session: ClientSession
    @Environment(\.dismiss) private var dismiss
    @State private var endpoint = ""
    @State private var token = ""
    @State private var error: String?
    @State private var confirmChange = false
    @State private var pendingChange = ConnectionChange.configure

    private enum ConnectionChange { case configure, disconnect }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField(text: $endpoint) { Text(L.key("workspace.endpoint")) }
                        .textContentType(.URL)
                        .autocorrectionDisabled()
                    SecureField(text: $token) { Text(L.key("workspace.token")) }
                        .autocorrectionDisabled()
                    Text(L.key("workspace.sessionHint"))
                        .font(.caption).foregroundStyle(.secondary)
                    if let error { Text(error).foregroundStyle(.red) }
                    Button { request(.configure) } label: { Text(L.key("workspace.useConnection")) }
                        .disabled(endpoint.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || token.isEmpty)
                }
                if let configured = session.endpoint {
                    Section {
                        Text(configured).font(.caption).textSelection(.enabled)
                        Button(role: .destructive) {
                            request(.disconnect)
                        } label: { Text(L.key("workspace.disconnect")) }
                    } header: { Text(L.key("workspace.configured")) }
                }
            }
            .formStyle(.grouped)
            .navigationTitle(Text(L.key("workspace.connection")))
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button { dismiss() } label: { Text(L.key("workspace.done")) }
                }
            }
        }
        .frame(minWidth: 320, minHeight: 370)
        .onAppear { endpoint = session.endpoint ?? "http://127.0.0.1:3456" }
        .confirmationDialog(Text(L.key("workspace.discardTitle")), isPresented: $confirmChange,
                            titleVisibility: .visible) {
            Button(role: .destructive) { perform(pendingChange) } label: { Text(L.key("workspace.discard")) }
            Button(role: .cancel) {} label: { Text(L.key("workspace.keepEditing")) }
        } message: { Text(L.key("workspace.discardHint")) }
    }

    private func request(_ change: ConnectionChange) {
        if session.hasUnsavedChanges {
            pendingChange = change
            confirmChange = true
        } else { perform(change) }
    }

    private func perform(_ change: ConnectionChange) {
        switch change {
        case .configure: configure()
        case .disconnect:
            session.disconnect()
            token = ""
            dismiss()
        }
    }

    private func configure() {
        do {
            try session.connect(endpoint: endpoint, token: token)
            token = ""
            dismiss()
        } catch ClientSessionError.missingToken {
            error = L.string("workspace.invalidToken")
        } catch {
            self.error = L.string("workspace.invalidEndpoint")
        }
    }
}
