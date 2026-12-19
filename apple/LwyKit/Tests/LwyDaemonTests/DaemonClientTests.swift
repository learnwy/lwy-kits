import Foundation
@testable import LwyDaemon
import Testing

/// A fake daemon transport that records the request and answers with `status` and `payload`.
private func client(boundary: String = "base", credential: DaemonCredential? = DaemonCredential("t0"),
                    status: Int = 200, payload: Data = Data("{}".utf8),
                    capture: RequestBox? = nil) -> DaemonClient {
    DaemonClient(baseURL: URL(string: "https://10.0.0.2:3456")!, boundary: boundary, credential: credential,
                 transport: { request in
                     capture?.set(request)
                     return (payload, HTTPURLResponse(url: request.url!, statusCode: status,
                                                      httpVersion: nil, headerFields: ["X-Trace": "1"])!)
                 })
}

private struct Empty: Codable, Equatable {}

@Suite("Daemon request grammar, aligned with the web useApi")
struct DaemonURLTests {
    @Test("Encoded nested entity identity remains one route segment")
    func encodedEntityIdentitySurvives() throws {
        let url = try client(boundary: "synthetic").url(for: "api/entities/oss/agent/workflow%2Freview")
        #expect(URLComponents(url: url, resolvingAgainstBaseURL: false)?.percentEncodedPath
            == "/api/entities/oss/agent/workflow%2Freview")
    }

    @Test("A non-base boundary is appended; base adds nothing; a named one is kept")
    func boundaryQuery() throws {
        #expect(try client(boundary: "self").url(for: "api/models").query == "boundary=self")
        #expect(try client(boundary: "base").url(for: "/api/models").query == nil)
        let named = try client(boundary: "self").url(for: "api/models?boundary=work")
        #expect(named.query == "boundary=work")
    }

    @Test("The caller's query is kept byte for byte beside the boundary")
    func existingFiltersSurvive() throws {
        let url = try client(boundary: "self").url(for: "api/events?limit=20&name=a%26b")
        #expect(url.path == "/api/events")
        #expect(url.query == "limit=20&name=a%26b&boundary=self")
    }

    @Test("Absolute URLs and dot segments are refused before any request", arguments: [
        "https://other.test/api/models", "//other.test/api/models", "/api/../ext/x", "/api/./models",
        "/api/%2e%2e/ext/x", "/api/%2E/models",
    ])
    func refusedPaths(_ path: String) {
        #expect(throws: DaemonClientError.invalidRequest) { try client().url(for: path) }
    }
}

@Suite("Daemon authentication and status mapping")
struct DaemonAuthTests {
    @Test("Session, explicit bearer, and none set the header; a caller's Authorization is dropped")
    func authorizationHeader() throws {
        let c = client(credential: DaemonCredential("secret-1"))
        let header = "Authorization"
        #expect(try c.request("GET", "/api/x").value(forHTTPHeaderField: header) == "Bearer secret-1")
        #expect(try c.request("GET", "/api/x", auth: .bearer("scoped")).value(forHTTPHeaderField: header)
            == "Bearer scoped")
        #expect(try c.request("GET", "/api/x", auth: .none).value(forHTTPHeaderField: header) == nil)
        let forged = try c.request("GET", "/api/x", auth: .none, headers: ["authorization": "Bearer forged"])
        #expect(forged.value(forHTTPHeaderField: header) == nil)
        #expect(try c.request("GET", "/api/x").timeoutInterval == DaemonClient.defaultTimeout)
    }

    @Test("A revoked credential sends no token")
    func revokedCredential() throws {
        let credential = DaemonCredential("secret-1")
        let c = client(credential: credential)
        credential.revoke()
        #expect(try c.request("GET", "/api/x").value(forHTTPHeaderField: "Authorization") == nil)
    }

    @Test("Checked calls map each failure to its own error", arguments: [
        (401, DaemonClientError.unauthorized), (503, .http(503)), (404, .http(404)), (302, .redirectRefused),
    ])
    func statusMapping(_ status: Int, _ expected: DaemonClientError) async {
        await #expect(throws: expected) { _ = try await client(status: status).get("api/models", as: Empty.self) }
    }

    @Test("A raw send returns any status as an answer, with lowercased headers")
    func rawSend() async throws {
        let response = try await client(status: 401, payload: Data("no".utf8)).send("GET", "/api/x")
        #expect(response.status == 401)
        #expect(response.body == Data("no".utf8))
        #expect(response.headers["x-trace"] == "1")
    }

    @Test("A transport failure is offline; a transport's own refusal passes through")
    func transportErrors() async {
        let failing = DaemonClient(baseURL: URL(string: "http://127.0.0.1:3456")!,
                                   transport: { _ in throw URLError(.cannotConnectToHost) })
        await #expect(throws: DaemonClientError.offline) { _ = try await failing.data("GET", "/api/x") }
        let refusing = DaemonClient(baseURL: URL(string: "http://127.0.0.1:3456")!,
                                    transport: { _ in throw DaemonClientError.redirectRefused })
        await #expect(throws: DaemonClientError.redirectRefused) { _ = try await refusing.data("GET", "/api/x") }
    }

    @Test("A body that does not decode is an invalid response")
    func undecodable() async {
        await #expect(throws: DaemonClientError.invalidResponse) {
            _ = try await client(payload: Data("[".utf8)).get("api/models", as: Empty.self)
        }
    }

    @Test("Posting encodes JSON with its content type")
    func postJSON() async throws {
        let seen = RequestBox()
        let decoded: Empty = try await client(capture: seen).post("api/things", json: ["name": "x"])
        #expect(decoded == Empty())
        #expect(seen.value?.httpMethod == "POST")
        #expect(seen.value?.value(forHTTPHeaderField: "Content-Type") == "application/json")
        #expect(seen.value?.httpBody == Data(#"{"name":"x"}"#.utf8))
    }
}

@Suite("Redirects never carry the token to another origin")
struct DaemonRedirectTests {
    @Test("Cross-origin redirects are refused", arguments: [
        "https://other.test/api/models", "http://example.test/api/models", "https://example.test:8443/api/models",
    ])
    func otherOriginsAreRefused(_ value: String) {
        #expect(!RedirectPolicy.sameOrigin.allows(from: URL(string: "https://example.test/api/models")!,
                                                  to: URL(string: value)!))
    }

    @Test("Same-origin redirects are followed; refuseAll follows none")
    func sameOrigin() {
        let from = URL(string: "https://example.test/api/models")!
        let to = URL(string: "https://example.test:443/api/models/")!
        #expect(RedirectPolicy.sameOrigin.allows(from: from, to: to))
        #expect(!RedirectPolicy.refuseAll.allows(from: from, to: to))
    }

    @Test("The session delegate answers a cross-origin redirect with nil and a same-origin one with the request")
    func guardDecision() async {
        let session = URLSession(configuration: .ephemeral)
        defer { session.invalidateAndCancel() }
        let task = session.dataTask(with: URL(string: "https://example.test/api/models")!)
        let guardian = RedirectGuard(policy: .sameOrigin)
        let response = HTTPURLResponse(url: URL(string: "https://example.test/api/models")!, statusCode: 302,
                                       httpVersion: nil, headerFields: nil)!
        let away = await withCheckedContinuation { done in
            guardian.urlSession(session, task: task, willPerformHTTPRedirection: response,
                                newRequest: URLRequest(url: URL(string: "https://evil.test/collect")!)) { done.resume(returning: $0) }
        }
        #expect(away == nil)
        let home = await withCheckedContinuation { done in
            guardian.urlSession(session, task: task, willPerformHTTPRedirection: response,
                                newRequest: URLRequest(url: URL(string: "https://example.test/api/other")!)) { done.resume(returning: $0) }
        }
        #expect(home?.url?.path == "/api/other")
    }
}

/// A small box for capturing requests across concurrency domains.
final class RequestBox: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: URLRequest?
    var value: URLRequest? { lock.withLock { stored } }
    func set(_ request: URLRequest) { lock.withLock { stored = request } }
}
