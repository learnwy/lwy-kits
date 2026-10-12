import Foundation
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
