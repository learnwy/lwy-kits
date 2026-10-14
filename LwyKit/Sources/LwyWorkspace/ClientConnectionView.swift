import LwyDesign
import LwyI18n
import SwiftUI

@MainActor
struct ClientConnectionView: View {
    @Bindable var session: ClientSession
    @Environment(\.dismiss) private var dismiss
    @State private var endpoint = ""
    @State private var token = ""
    @State private var error: ClientSessionError?
    @State private var checking = false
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
                    if let error { Text(L.key(String.LocalizationValue(Self.messageKey(for: error)))).foregroundStyle(.token(.crit)) }
                    Button { request(.configure) } label: {
                        HStack(spacing: 8) {
                            Text(L.key("workspace.useConnection"))
                            if checking { ProgressView().controlSize(.small) }
                        }
                    }
                    .disabled(checking || endpoint.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || token.isEmpty)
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

    /// Checks the credential with the daemon first; the connection changes only when it accepts.
    private func configure() {
        checking = true
        error = nil
        Task {
            defer { checking = false }
            do {
                try await session.verifyAndConnect(endpoint: endpoint, token: token)
                token = ""
                dismiss()
            } catch let failure as ClientSessionError {
                error = failure
            } catch {
                self.error = .unreachable
            }
        }
    }

    static func messageKey(for error: ClientSessionError) -> String {
        switch error {
        case .invalidEndpoint: "workspace.invalidEndpoint"
        case .missingToken: "workspace.invalidToken"
        case .invalidToken: "workspace.tokenRejected"
        case .unreachable: "workspace.unreachable"
        }
    }
}
