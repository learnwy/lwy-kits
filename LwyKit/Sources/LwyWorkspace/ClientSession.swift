import Foundation
import Observation
import LwyClient

public enum ClientSessionError: Error, Equatable {
    case invalidEndpoint
    case missingToken
}

/// A connection belongs to this app session. Credentials are never written to preferences.
@MainActor
@Observable
public final class ClientSession {
    public private(set) var generation = UUID()
    public private(set) var endpoint: String?
    public var connected: Bool { endpoint != nil }

    private var baseURL: URL?
    private var tokens = InMemoryTokenStore()
    private var clients: [String: ApiClient] = [:]
    private var dirtyFeatures: Set<String> = []

    public var hasUnsavedChanges: Bool { !dirtyFeatures.isEmpty }

    public func hasUnsavedChanges(for featureID: String) -> Bool {
        dirtyFeatures.contains(featureID)
    }

    /// An editor reports its state; the shell owns confirmation before removing that view.
    public func setUnsavedChanges(_ dirty: Bool, for featureID: String) {
        if dirty { dirtyFeatures.insert(featureID) }
        else { dirtyFeatures.remove(featureID) }
    }

    public init() {}

    /// Installs a validated connection configuration; a feature request establishes reachability.
    public func connect(endpoint: String, token: String) throws {
        let cleaned = endpoint.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let parts = URLComponents(string: cleaned),
              let host = parts.host?.lowercased(), !host.isEmpty,
              parts.user == nil, parts.password == nil,
              parts.query == nil, parts.fragment == nil,
              parts.path.isEmpty || parts.path == "/",
              parts.scheme == "https" || (parts.scheme == "http" && Self.isLoopback(host)),
              let url = parts.url
        else { throw ClientSessionError.invalidEndpoint }
        let credential = token.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !credential.isEmpty, !credential.contains(where: { $0.isNewline })
        else { throw ClientSessionError.missingToken }
        tokens.setToken(nil)
        clients.removeAll()
        dirtyFeatures.removeAll()
        tokens = InMemoryTokenStore(credential)
        baseURL = url
        self.endpoint = url.absoluteString
        generation = UUID()
    }

    public func disconnect() {
        tokens.setToken(nil)
        clients.removeAll()
        dirtyFeatures.removeAll()
        baseURL = nil
        endpoint = nil
        generation = UUID()
    }

    public func api(boundary: String = "base") -> ApiClient? {
        guard let baseURL else { return nil }
        if let existing = clients[boundary] { return existing }
        let client = ApiClient(baseURL: baseURL, boundary: boundary, tokenStore: tokens)
        clients[boundary] = client
        return client
    }

    private static func isLoopback(_ host: String) -> Bool {
        host == "localhost" || host == "127.0.0.1" || host == "[::1]" || host == "::1"
    }
}
