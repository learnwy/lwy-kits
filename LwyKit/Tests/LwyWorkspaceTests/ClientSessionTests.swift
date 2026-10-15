import Foundation
import LwyI18n
@testable import LwyWorkspace
import Testing

@Suite("App session connection ownership")
@MainActor
struct ClientSessionTests {
    @Test("Only validated connections configure the session and disconnect clears it")
    func connectionLifecycle() throws {
        let session = ClientSession()
        #expect(!session.connected)
        let initial = session.generation
        try session.connect(endpoint: "https://example.test", token: "session-token")
        #expect(session.connected)
        #expect(session.endpoint == "https://example.test")
        #expect(session.generation != initial)
        let generation = session.generation
        session.disconnect()
        #expect(!session.connected)
        #expect(session.endpoint == nil)
        #expect(session.generation != generation)
    }

    @Test("Invalid replacements preserve the active connection", arguments: [
        "http://example.test", "https://token@example.test", "https://example.test/path",
        "https://example.test?token=x", "file:///tmp/example", "https://example.test#token",
    ])
    func refusesInvalidEndpoints(_ endpoint: String) throws {
        let session = ClientSession()
        try session.connect(endpoint: "https://example.test", token: "session-token")
        let generation = session.generation
        session.setUnsavedChanges(true, for: "editor")
        #expect(throws: ClientSessionError.invalidEndpoint) {
            try session.connect(endpoint: endpoint, token: "replacement")
        }
        #expect(session.generation == generation)
        #expect(session.endpoint == "https://example.test")
        #expect(session.hasUnsavedChanges(for: "editor"))
    }

    @Test("Missing or multiline credentials cannot configure a connection", arguments: ["", "  ", "a\nb"])
    func refusesInvalidTokens(_ token: String) {
        let session = ClientSession()
        #expect(throws: ClientSessionError.missingToken) {
            try session.connect(endpoint: "https://example.test", token: token)
        }
        #expect(!session.connected)
    }

    @Test("An attachment is created once, sees the current connection, and follows every change")
    func attachmentsFollowTheConnection() throws {
        let session = ClientSession()
        try session.connect(endpoint: "https://example.test/", token: " session-token ")
        let probe = session.attachment(ConnectionProbe.self)
        #expect(probe === session.attachment(ConnectionProbe.self))
        #expect(probe.seen == [ClientConnection(baseURL: URL(string: "https://example.test/")!, token: "session-token")])

        session.setUnsavedChanges(true, for: "editor")
        try session.connect(endpoint: "http://127.0.0.1:3456", token: "replacement")
        #expect(!session.hasUnsavedChanges)
        #expect(probe.seen.last == ClientConnection(baseURL: URL(string: "http://127.0.0.1:3456")!, token: "replacement"))
        #expect(throws: ClientSessionError.invalidEndpoint) {
            try session.connect(endpoint: "http://example.test", token: "rejected")
        }
        #expect(probe.seen.count == 2, "a rejected replacement changes nothing")
        session.disconnect()
        #expect(probe.seen.count == 3)
        #expect(probe.seen.last == .some(nil))
        #expect(session.attachment(DisconnectedProbe.self).seen == [nil])
    }
}

@Suite("App session credential store")
@MainActor
struct ClientSessionCredentialTests {
    @Test("A saved connection is restored at creation, written on connect, and cleared on disconnect")
    func storeLifecycle() throws {
        let saved = ClientConnection(baseURL: URL(string: "https://example.test")!, token: "kept")
        let store = InMemoryCredentialStore(saved)
        let session = ClientSession(credentials: store)
        #expect(session.connected)
        #expect(session.endpoint == "https://example.test")
        #expect(session.attachment(ConnectionProbe.self).seen == [saved])

        try session.connect(endpoint: "http://127.0.0.1:3456", token: "replacement")
        #expect(store.load() == ClientConnection(baseURL: URL(string: "http://127.0.0.1:3456")!, token: "replacement"))

        #expect(throws: ClientSessionError.missingToken) {
            try session.connect(endpoint: "http://127.0.0.1:3456", token: " ")
        }
        #expect(store.load()?.token == "replacement", "a rejected connection is not saved")

        session.disconnect()
        #expect(store.load() == nil)
        #expect(ClientSession(credentials: store).connected == false)
    }

    @Test("Without a store every session starts disconnected")
    func noStore() throws {
        let session = ClientSession()
        try session.connect(endpoint: "https://example.test", token: "session-token")
        #expect(!ClientSession().connected)
    }
}

@Suite("App session credential check")
@MainActor
struct ClientSessionVerificationTests {
    /// A synthetic daemon: records each request and answers `/api/session` with `status`, or
    /// fails the exchange when `status` is `nil`.
    @MainActor
    private final class Daemon {
        var requests: [URLRequest] = []
        var status: Int? = 200

        func transport(_ request: URLRequest) async throws -> (Data, URLResponse) {
            requests.append(request)
            guard let status else { throw URLError(.cannotConnectToHost) }
            return (Data(), HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil, headerFields: nil)!)
        }
    }

    private static let current = ClientConnection(baseURL: URL(string: "https://example.test")!, token: "current")

    private func session(_ daemon: Daemon, store: InMemoryCredentialStore) -> ClientSession {
        let session = ClientSession(credentials: store)
        session.transport = { try await daemon.transport($0) }
        return session
    }

    @Test("An accepted credential is installed and saved, trimmed, after one check")
    func acceptedCredential() async throws {
        let daemon = Daemon()
        let store = InMemoryCredentialStore(Self.current)
        let session = session(daemon, store: store)
        let probe = session.attachment(ConnectionProbe.self)
        try await session.verifyAndConnect(endpoint: " http://127.0.0.1:3456 \n", token: "  replacement\n")

        let expected = ClientConnection(baseURL: URL(string: "http://127.0.0.1:3456")!, token: "replacement")
        #expect(daemon.requests.count == 1)
        #expect(daemon.requests.first?.url?.absoluteString == "http://127.0.0.1:3456/api/session")
        #expect(daemon.requests.first?.value(forHTTPHeaderField: "Authorization") == "Bearer replacement")
        #expect(session.endpoint == "http://127.0.0.1:3456")
        #expect(store.load() == expected)
        #expect(probe.seen.last == expected)
    }

    @Test("A refused or unverifiable credential changes nothing",
          arguments: [(Int?.some(401), ClientSessionError.invalidToken), (404, .unreachable), (nil, .unreachable)])
    func refusedCredential(_ status: Int?, _ expected: ClientSessionError) async {
        let daemon = Daemon()
        daemon.status = status
        let store = InMemoryCredentialStore(Self.current)
        let session = session(daemon, store: store)
        let probe = session.attachment(ConnectionProbe.self)
        let generation = session.generation
        session.setUnsavedChanges(true, for: "editor")

        await #expect(throws: expected) {
            try await session.verifyAndConnect(endpoint: "http://127.0.0.1:3456", token: "stale")
        }
        #expect(daemon.requests.count == 1)
        #expect(session.endpoint == "https://example.test")
        #expect(session.generation == generation)
        #expect(session.hasUnsavedChanges(for: "editor"))
        #expect(store.load() == Self.current, "saved credentials are untouched")
        #expect(probe.seen == [Self.current], "attachments see no change")
    }

    @Test("Inputs that fail local validation are never sent")
    func invalidInputsSendNothing() async {
        let daemon = Daemon()
        let session = session(daemon, store: InMemoryCredentialStore())
        await #expect(throws: ClientSessionError.missingToken) {
            try await session.verifyAndConnect(endpoint: "http://127.0.0.1:3456", token: " \n")
        }
        await #expect(throws: ClientSessionError.invalidEndpoint) {
            try await session.verifyAndConnect(endpoint: "http://example.test", token: "token")
        }
        #expect(daemon.requests.isEmpty)
        #expect(!session.connected)
    }

    @Test("Each failure has its own message key")
    func messageKeys() {
        #expect(ClientSessionError.missingToken.messageKey == .workspaceInvalidToken)
        #expect(ClientSessionError.invalidEndpoint.messageKey == .workspaceInvalidEndpoint)
        #expect(ClientSessionError.invalidToken.messageKey == .workspaceTokenRejected)
        #expect(ClientSessionError.unreachable.messageKey == .workspaceUnreachable)
        #expect(ClientSessionError.unreachable.userFacingError.title.key == LwyKitStringKey.workspaceUnreachable.rawValue)
    }

    @Test("A connection settings request stays until the settings feature clears it")
    func connectionSettingsRequest() {
        let session = ClientSession()
        #expect(!session.connectionSettingsRequested)
        session.requestConnectionSettings()
        #expect(session.connectionSettingsRequested)
        session.clearConnectionSettingsRequest()
        #expect(!session.connectionSettingsRequested)
    }

    @Test("Only a feature that needs the daemon carries a connection notice")
    func connectionNotice() {
        #expect(ConnectionNotice.current(connected: false, refused: false, featureNeedsConnection: true) == .notConnected)
        #expect(ConnectionNotice.current(connected: true, refused: true, featureNeedsConnection: true) == .refused)
        #expect(ConnectionNotice.current(connected: true, refused: false, featureNeedsConnection: true) == nil)
        #expect(ConnectionNotice.current(connected: false, refused: false, featureNeedsConnection: false) == nil)
        #expect(ConnectionNotice.current(connected: true, refused: true, featureNeedsConnection: false) == nil)
    }
}

@MainActor private final class ConnectionProbe: ClientSessionAttachment {
    var seen: [ClientConnection?]
    init(connection: ClientConnection?) { seen = [connection] }
    func connectionDidChange(to connection: ClientConnection?) { seen.append(connection) }
}

@MainActor private final class DisconnectedProbe: ClientSessionAttachment {
    var seen: [ClientConnection?]
    init(connection: ClientConnection?) { seen = [connection] }
    func connectionDidChange(to connection: ClientConnection?) { seen.append(connection) }
}
