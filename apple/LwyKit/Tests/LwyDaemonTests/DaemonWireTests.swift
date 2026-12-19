import Foundation
@testable import LwyDaemon
import Testing

/// `Fixtures/daemon-wire.json`: the daemon's wire values exactly as the Rust contract serializes them.
private enum DaemonWireFixtures {
    static let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // LwyDaemonTests
        .deletingLastPathComponent() // Tests
        .deletingLastPathComponent() // LwyKit
        .appendingPathComponent("Fixtures/daemon-wire.json")

    /// The fixture `name`'s JSON bytes.
    static func data(_ name: String) throws -> Data {
        let all = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        return try JSONSerialization.data(withJSONObject: #require(all[name]), options: [.fragmentsAllowed])
    }

    /// Decodes fixture `name` as `T`, and requires the value to encode back to the same JSON.
    static func roundTrip<T: Codable>(_ name: String, as _: T.Type) throws -> T {
        let original = try data(name)
        let value = try JSONDecoder().decode(T.self, from: original)
        let again = try JSONSerialization.jsonObject(with: JSONEncoder().encode(value), options: [.fragmentsAllowed])
        let expected = try JSONSerialization.jsonObject(with: original, options: [.fragmentsAllowed])
        #expect((again as? NSObject) == (expected as? NSObject), "\(name) does not encode back to the Rust JSON")
        return value
    }
}

@Suite("Daemon wire types against the Rust fixtures")
struct DaemonWireFixtureTests {
    @Test("Every fixture decodes with the generated types and encodes back unchanged")
    func decodes() throws {
        let error = try DaemonWireFixtures.roundTrip("errorBody", as: ErrorBody.self)
        #expect(error == ErrorBody(code: .conflict, message: "the feature workspace is not ready", check: "worktree",
                                   detail: "worktree missing", fix: "run `lwy feature update`"))
        let minimal = try DaemonWireFixtures.roundTrip("errorBodyMinimal", as: ErrorBody.self)
        #expect(minimal.code == .notFound && minimal.detail == nil && minimal.fix == nil && minimal.check == nil)
        let registry = try DaemonWireFixtures.roundTrip("registry", as: [ExtensionEntry].self)
        #expect(registry.map(\.id) == ["lab", "empty"])
        #expect(registry.first?.features.map(\.ui) == [.static, .service, .route])
        #expect(registry.first?.service == ExtensionService(host: "127.0.0.1", port: 4610, listening: false, serve: "lab"))
        #expect(registry.last?.service == nil && registry.last?.features.isEmpty == true)
        let snapshot = try DaemonWireFixtures.roundTrip("snapshot", as: ExtensionSnapshot.self)
        #expect(snapshot.files.map(\.size) == [812, 40960])
        let token = try DaemonWireFixtures.roundTrip("scopedToken", as: ScopedToken.self)
        // The count is the behavior: a scoped token is 32 bytes, 64 hex characters.
        // swiftlint:disable:next no_pinned_collection_size
        #expect(token.expiresIn == 3600 && token.token.count == 64)
        let ticket = try DaemonWireFixtures.roundTrip("streamTicket", as: StreamTicket.self)
        #expect(ticket.expiresIn == 30 && !ticket.ticket.isEmpty)
        let event = try DaemonWireFixtures.roundTrip("storeChanged", as: ExtensionEvent.self)
        #expect(event == ExtensionEvent(extension: "lab", type: .storeChanged, key: "draft"))
        let menu = try DaemonWireFixtures.roundTrip("menu", as: Menu.self)
        #expect(menu.groups.last?.group == nil)
        _ = try DaemonWireFixtures.roundTrip("menuInput", as: [ExtensionEntry].self)
        let order = try DaemonWireFixtures.roundTrip("navOrder", as: [NavGroup].self)
        #expect(order == NavGroup.allCases)
    }
}

/// A client whose transport answers `status` with `body`.
private func answering(_ status: Int, _ body: String) -> DaemonClient {
    DaemonClient(baseURL: URL(string: "http://127.0.0.1:3456")!, transport: { request in
        (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil,
                                          headerFields: ["Content-Type": "application/json"])!)
    })
}

@Suite("Daemon refusals decode into typed errors")
struct DaemonErrorBodyTests {
    @Test("A refusal with an ErrorBody carries it, so callers branch on its code")
    func typed() async throws {
        let body = #"{"code":"conflict","message":"not ready","detail":"worktree missing","fix":"update","check":"worktree"}"#
        do {
            _ = try await answering(409, body).data("GET", "/api/feature/x")
            Issue.record("a 409 must throw")
        } catch let error as DaemonClientError {
            #expect(error == .daemon(status: 409, ErrorBody(code: .conflict, message: "not ready", check: "worktree",
                                                            detail: "worktree missing", fix: "update")))
            #expect(error.code == .conflict && error.status == 409)
        }
    }

    @Test("Bodies that are not an ErrorBody keep the status-only error; 401 stays unauthorized")
    func untyped() async {
        await #expect(throws: DaemonClientError.http(502)) { _ = try await answering(502, "Bad Gateway").data("GET", "/x") }
        await #expect(throws: DaemonClientError.http(404)) {
            _ = try await answering(404, #"{"message":"no code"}"#).data("GET", "/x")
        }
        await #expect(throws: DaemonClientError.unauthorized) {
            _ = try await answering(401, #"{"code":"unauthorized","message":"m"}"#).data("GET", "/x")
        }
        #expect(DaemonClientError.unauthorized.code == .unauthorized)
        #expect(DaemonClientError.http(500).code == nil && DaemonClientError.offline.status == nil)
    }
}

@Suite("Server-sent event parsing")
struct ServerSentEventParserTests {
    @Test("Messages complete on a blank line in chunks split anywhere; comments and empty messages are dropped")
    func parses() {
        let stream = ": keep-alive\n\nevent: store.changed\r\ndata: {\"a\":\ndata:1}\r\nid: 7\nretry: 10\n\n"
            + "data\n\nevent: ignored\n\nunknown: x\ndata:  two spaces\n\n"
        var parser = ServerSentEventParser()
        var messages: [ServerSentEvent] = []
        for byte in Array(stream.utf8) {
            messages += parser.feed([byte])
        }
        #expect(messages == [
            ServerSentEvent(event: "store.changed", data: "{\"a\":\n1}", id: "7"),
            ServerSentEvent(event: "message", data: "", id: "7"),
            ServerSentEvent(event: "message", data: " two spaces", id: "7"),
        ])
        var whole = ServerSentEventParser()
        #expect(whole.feed(Array(stream.utf8)) == messages)
    }

    @Test("An unfinished message waits for its blank line")
    func partial() {
        var parser = ServerSentEventParser()
        #expect(parser.feed(Array("event: e\ndata: x\n".utf8)).isEmpty)
        #expect(parser.feed(Array("\n".utf8)) == [ServerSentEvent(event: "e", data: "x")])
    }
}

/// A client whose stream transport answers `status` with `type` and the body `chunks`.
private func streaming(_ status: Int, type: String = "text/event-stream", _ chunks: [String],
                       seen: RequestBox? = nil) -> DaemonClient {
    DaemonClient(baseURL: URL(string: "http://127.0.0.1:3456")!, credential: DaemonCredential("t0"),
                 transport: { _ in throw URLError(.badServerResponse) },
                 streamTransport: { request in
                     seen?.set(request)
                     let body = AsyncThrowingStream<Data, any Error> { continuation in
                         for chunk in chunks {
                             continuation.yield(Data(chunk.utf8))
                         }
                         continuation.finish()
                     }
                     return (HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil,
                                             headerFields: ["Content-Type": type])!, body)
                 })
}

@Suite("Daemon event streams")
struct DaemonEventStreamTests {
    @Test("A 2xx event stream yields its messages under the client's grammar and auth")
    func streams() async throws {
        let seen = RequestBox()
        let client = streaming(200, ["event: a\nda", "ta: 1\n\n: ping\n\nevent: b\ndata: 2\n\n"], seen: seen)
        var messages: [ServerSentEvent] = []
        for try await message in try await client.events("/api/ext/lab/events?ticket=x", auth: .none) {
            messages.append(message)
        }
        #expect(messages == [ServerSentEvent(event: "a", data: "1"), ServerSentEvent(event: "b", data: "2")])
        let request = try #require(seen.value)
        #expect(request.url?.query == "ticket=x")
        #expect(request.value(forHTTPHeaderField: "Authorization") == nil)
        #expect(request.value(forHTTPHeaderField: "Accept") == "text/event-stream")
        #expect(request.timeoutInterval == DaemonClient.streamIdleTimeout)
    }

    @Test("Refusals throw the same typed errors as a checked call")
    func refusals() async {
        await #expect(throws: DaemonClientError.unauthorized) {
            _ = try await streaming(401, type: "application/json", [#"{"code":"unauthorized","message":"m"}"#])
                .events("/api/ext/lab/events")
        }
        await #expect(throws: DaemonClientError.daemon(status: 404, ErrorBody(code: .notFound, message: "unknown"))) {
            _ = try await streaming(404, type: "application/json", [#"{"code":"not_found","#, #""message":"unknown"}"#])
                .events("/api/ext/lab/events")
        }
        await #expect(throws: DaemonClientError.invalidResponse) {
            _ = try await streaming(200, type: "text/html", ["<h1>"]).events("/api/ext/lab/events")
        }
        let unreachable = DaemonClient(baseURL: URL(string: "http://127.0.0.1:3456")!,
                                       streamTransport: { _ in throw URLError(.cannotConnectToHost) })
        await #expect(throws: DaemonClientError.offline) { _ = try await unreachable.events("/api/x") }
        await #expect(throws: DaemonClientError.invalidRequest) {
            _ = try await streaming(200, []).events("https://elsewhere.example/api/x")
        }
    }

    @Test("A dropped connection ends the message stream with offline")
    func dropped() async throws {
        let client = DaemonClient(baseURL: URL(string: "http://127.0.0.1:3456")!, streamTransport: { request in
            let body = AsyncThrowingStream<Data, any Error> { continuation in
                continuation.yield(Data("data: 1\n\n".utf8))
                continuation.finish(throwing: URLError(.networkConnectionLost))
            }
            return (HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil,
                                    headerFields: ["Content-Type": "text/event-stream"])!, body)
        })
        var received: [String] = []
        await #expect(throws: DaemonClientError.offline) {
            for try await message in try await client.events("/api/x") {
                received.append(message.data)
            }
        }
        #expect(received == ["1"])
    }
}
