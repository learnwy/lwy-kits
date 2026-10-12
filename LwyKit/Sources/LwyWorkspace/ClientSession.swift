import Foundation
import Observation

public enum ClientSessionError: Error, Equatable {
    case invalidEndpoint
    case missingToken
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

    private let credentials: ClientCredentialStore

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
        dirtyFeatures.removeAll()
        let replacement = ClientConnection(baseURL: url, token: credential)
        connection = replacement
        self.endpoint = url.absoluteString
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
