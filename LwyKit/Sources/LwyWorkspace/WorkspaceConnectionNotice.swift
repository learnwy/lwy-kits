import LwyDesign
import LwyI18n
import SwiftUI

/// Why the workspace asks the user to fix the connection.
enum ConnectionNotice: Equatable {
    /// No endpoint and token are configured.
    case notConnected
    /// The daemon answered the session's token with 401.
    case refused

    /// The notice for a feature that needs the daemon (`refreshesWithConnection`); offline
    /// features and settings itself carry none.
    static func current(connected: Bool, refused: Bool, featureNeedsConnection: Bool) -> ConnectionNotice? {
        guard featureNeedsConnection else { return nil }
        if !connected { return .notConnected }
        return refused ? .refused : nil
    }
}

/// The bar above a feature that cannot reach the daemon, with the way to fix it.
struct WorkspaceConnectionNotice: View {
    let notice: ConnectionNotice
    let placement: ClientConnectionPlacement
    let open: () -> Void

    var body: some View {
        HStack(spacing: LwyTokens.Space.step3) {
            AppIcon.warning.image.foregroundStyle(.token(.warn))
            VStack(alignment: .leading, spacing: LwyTokens.Space.step1) {
                Text(L.key(notice == .refused ? .workspaceTokenRejected : .workspaceNotConnected))
                    .font(.callout.weight(.semibold))
                Text(L.key(.workspaceNeedsConnection))
                    .font(.caption).foregroundStyle(.secondary)
            }
            Spacer(minLength: LwyTokens.Space.step3)
            Button(action: open) {
                Text(L.key(placement == .settingsFeature ? .workspaceOpenSettings : .workspaceConnection))
            }
            .accessibilityIdentifier("workspace.openConnectionSettings")
        }
        .padding(.horizontal, LwyTokens.Space.step5)
        .padding(.vertical, LwyTokens.Space.step3)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("workspace.connectionNotice")
    }
}
