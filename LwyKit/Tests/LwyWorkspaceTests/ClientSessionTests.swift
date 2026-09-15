import Foundation
import Testing
@testable import LwyWorkspace

@Suite("App session connection ownership")
@MainActor
struct ClientSessionTests {
    @Test("Only validated connections create scoped clients and disconnect discards them")
    func connectionLifecycle() throws {
        let session = ClientSession()
        #expect(session.api() == nil)
        let initial = session.generation
        try session.connect(endpoint: "https://example.test", token: "session-token")
        let first = try #require(session.api(boundary: "synthetic"))
        #expect(first === session.api(boundary: "synthetic"))
        #expect(session.connected)
        #expect(session.generation != initial)
        let generation = session.generation
        session.disconnect()
        #expect(!session.connected)
        #expect(session.api(boundary: "synthetic") == nil)
        #expect(session.generation != generation)
        try session.connect(endpoint: "http://127.0.0.1:3456", token: "replacement")
        #expect(first !== session.api(boundary: "synthetic"))
    }

    @Test("Invalid replacements preserve the active connection", arguments: [
        "http://example.test", "https://token@example.test", "https://example.test/path",
        "https://example.test?token=x", "file:///tmp/example", "https://example.test#token"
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
}
