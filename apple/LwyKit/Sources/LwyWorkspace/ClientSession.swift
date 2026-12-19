import Foundation
import LwyDaemon
import Observation

public enum ClientSessionError: Error, Equatable {
    case invalidEndpoint
    case missingToken
    /// The daemon answered the credential check with 401.
    case invalidToken
    /// The credential check got no answer, or an answer other than success or 401.
    case unreachable
}

/// A validated connection configuration: the daemon origin and the credential for it.
public struct ClientConnection: Sendable, Equatable {
    public let baseURL: URL
    public let token: String
}

/// Product state carried by a session, such as the transport clients derived from its connection
/// or a paired device. The session creates each attachment type once, when it is first requested,
/// and tells it about every later connection change; an attachment keeps its own observable
/// state.
@MainActor
public protocol ClientSessionAttachment: AnyObject {
    /// Creates the attachment for a session whose connection is currently `connection`.
    init(connection: ClientConnection?)
    /// The session installed a replacement connection, or disconnected (`nil`).
    func connectionDidChange(to connection: ClientConnection?)
}

/// A connection belongs to this app session. Credentials are never written to preferences;
/// a host that wants the connection remembered between launches passes a
/// `ClientCredentialStore` (the apps pass the Keychain), which the session restores from at
/// creation, writes on every accepted connection, and clears on disconnect.
@MainActor
@Observable
public final class ClientSession {
    /// One HTTP exchange of the session's `DaemonClient`; the redirect-guarded URLSession by
    /// default, injectable for tests.
    public typealias Transport = DaemonClient.Transport

    public private(set) var generation = UUID()
    public private(set) var endpoint: String?
    public var connected: Bool { endpoint != nil }

    private var connection: ClientConnection?
    private var dirtyFeatures: Set<String> = []
    /// Former feature id → current id, installed by the shell from its validated registry so a
    /// marker reported under a renamed feature's old id still guards that feature.
    private let featureAliases: [String: String]
    /// Product attachments by type, in creation order. Each one owns its observable state; the
    /// table itself is not observed, so creating one during a view update changes nothing.
    @ObservationIgnored private var attachments: [(id: ObjectIdentifier, value: any ClientSessionAttachment)] = []

    public var hasUnsavedChanges: Bool { !dirtyFeatures.isEmpty }

    public func hasUnsavedChanges(for featureID: String) -> Bool {
        dirtyFeatures.contains(canonical(featureID))
    }

    /// An editor reports its state; the shell owns confirmation before removing that view.
    public func setUnsavedChanges(_ dirty: Bool, for featureID: String) {
        if dirty { dirtyFeatures.insert(canonical(featureID)) }
        else { dirtyFeatures.remove(canonical(featureID)) }
    }

    /// The user asked the shell to fix the connection while the connection form lives in the
    /// settings feature (`ClientConnectionPlacement.settingsFeature`). The settings view that
    /// hosts ``ClientConnectionSettings`` shows it and then calls
    /// ``clearConnectionSettingsRequest()``.
    public private(set) var connectionSettingsRequested = false

    /// Asks the settings feature to show its connection section the next time it appears.
    public func requestConnectionSettings() { connectionSettingsRequested = true }

    /// The settings feature showed the connection section.
    public func clearConnectionSettingsRequest() { connectionSettingsRequested = false }

    private let credentials: ClientCredentialStore
    /// Carries the credential check of `verifyAndConnect`.
    @ObservationIgnored public var transport: Transport = DaemonTransport.standard()

    public convenience init(credentials: ClientCredentialStore = NoCredentialStore()) {
        self.init(featureAliases: [:], credentials: credentials)
    }

    init(featureAliases: [String: String], credentials: ClientCredentialStore = NoCredentialStore()) {
        self.featureAliases = featureAliases
        self.credentials = credentials
        if let saved = credentials.load() {
            connection = saved
            endpoint = saved.baseURL.absoluteString
        }
    }

    private func canonical(_ featureID: String) -> String { featureAliases[featureID] ?? featureID }

    /// The session's attachment of type `type`, created on first use.
    public func attachment<Attachment: ClientSessionAttachment>(_ type: Attachment.Type) -> Attachment {
        let id = ObjectIdentifier(type)
        if let existing = attachments.first(where: { $0.id == id })?.value as? Attachment { return existing }
        let created = Attachment(connection: connection)
        attachments.append((id, created))
        return created
    }

    /// Installs a validated connection configuration; a feature request establishes reachability.
    public func connect(endpoint: String, token: String) throws {
        try install(Self.validated(endpoint: endpoint, token: token))
    }

    /// Cleans and validates the inputs as `connect` does, asks the daemon whether it accepts the
    /// credential (`GET /api/session` through `transport`), and installs and saves the connection
    /// only when it answers with success. On any error the current connection, its saved
    /// credentials, and unsaved-change markers stay as they were.
    public func verifyAndConnect(endpoint: String, token: String) async throws {
        let candidate = try Self.validated(endpoint: endpoint, token: token)
        try await Self.check(candidate, transport: transport)
        install(candidate)
    }

    private static func validated(endpoint: String, token: String) throws -> ClientConnection {
        let cleaned = endpoint.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let parts = URLComponents(string: cleaned),
              let host = parts.host?.lowercased(), !host.isEmpty,
              parts.user == nil, parts.password == nil,
              parts.query == nil, parts.fragment == nil,
              parts.path.isEmpty || parts.path == "/",
              parts.scheme == "https" || (parts.scheme == "http" && Self.isLoopback(host)),
              let url = parts.url else { throw ClientSessionError.invalidEndpoint }
        let credential = token.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !credential.isEmpty, !credential.contains(where: \.isNewline) else { throw ClientSessionError.missingToken }
        return ClientConnection(baseURL: url, token: credential)
    }

    private static func check(_ candidate: ClientConnection, transport: @escaping Transport) async throws {
        let client = DaemonClient(baseURL: candidate.baseURL, timeout: 10, transport: transport)
        do {
            _ = try await client.data("GET", "/api/session", auth: .bearer(candidate.token))
        } catch DaemonClientError.unauthorized {
            throw ClientSessionError.invalidToken
        } catch {
            // The client logged the cause as a code; every other outcome leaves the token unproven.
            throw ClientSessionError.unreachable
        }
    }

    private func install(_ replacement: ClientConnection) {
        dirtyFeatures.removeAll()
        connection = replacement
        endpoint = replacement.baseURL.absoluteString
        generation = UUID()
        credentials.save(replacement)
        notifyAttachments(replacement)
    }

    public func disconnect() {
        dirtyFeatures.removeAll()
        connection = nil
        endpoint = nil
        generation = UUID()
        credentials.clear()
        notifyAttachments(nil)
    }

    private func notifyAttachments(_ connection: ClientConnection?) {
        for attachment in attachments {
            attachment.value.connectionDidChange(to: connection)
        }
    }

    private static func isLoopback(_ host: String) -> Bool {
        host == "localhost" || host == "127.0.0.1" || host == "[::1]" || host == "::1"
    }
}
