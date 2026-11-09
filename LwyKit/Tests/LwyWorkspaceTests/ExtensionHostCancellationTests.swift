import Foundation
import LwyDaemon
import LwyUI
@testable import LwyWorkspace
import Testing
import WebKit

@MainActor
private final class HeldHostServices: ExtensionHostServices {
    let owner: ExtensionHostCallOwner
    var callOwner: ExtensionHostCallOwner? { owner }
    var pending: [CheckedContinuation<HostCallResult, Never>] = []
    var started = 0
    var cancelled = false

    init(owner: ExtensionHostCallOwner) { self.owner = owner }
    func presentation() -> HostPresentation { HostPresentation() }
    func call(path _: String, init _: HostCallInit) async throws -> HostCallResult {
        started += 1
        return await withTaskCancellationHandler {
            await withCheckedContinuation { pending.append($0) }
        } onCancel: {
            Task { @MainActor [weak self] in self?.cancelled = true }
        }
    }

    func finish() { pending.removeFirst().resume(returning: HostCallResult(status: 200, headers: [:], body: "synthetic")) }
    func storeGet(key _: String) async throws -> JSONValue? { nil }
    func storeSet(key _: String, value _: JSONValue) async throws {}
    func storeDelete(key _: String) async throws {}
    func notify(title _: String, body _: String?) async throws {}
    func open(url _: String) async throws {}
    func clipboardWrite(content _: HostContent) async throws {}
    func download(name _: String, content _: HostContent) async throws -> HostDownloadOutcome { .cancelled }
}

@Suite("Hosted calls keep capacity across controller and document generations")
@MainActor
struct ExtensionHostCancellationTests {
    private func request(_ key: String) -> [String: Any] {
        ["lwyHost": ExtensionHostProtocol.version, "kind": "request", "id": 1,
         "callKey": key, "method": "call", "args": ["/api/fixture", [:]]]
    }

    private func controller(_ services: HeldHostServices) -> WebExtensionController {
        let origin = URL(string: "https://fixture.invalid")!
        return WebExtensionController(origin: origin, page: origin, services: services)
    }

    @Test("Replacement controllers cannot refill a budget held by a cancelled noncooperative call")
    func replacementCapacity() async {
        let owner = ExtensionHostCallOwner(capacity: 1)
        let services = HeldHostServices(owner: owner)
        let first = controller(services)
        var oldReplies: [HostReply] = []
        first.receive(request("old:1")) { oldReplies.append($0) }
        while services.pending.isEmpty { await Task.yield() }
        first.replaceDocument()
        for key in ["next:1", "again:1", "third:1"] {
            let next = controller(services)
            var refused: HostReply?
            next.receive(request(key)) { refused = $0 }
            while refused == nil { await Task.yield() }
            #expect(refused?.ok == false)
            #expect(services.started == 1)
            next.replaceDocument()
        }
        services.finish()
        // A subsequent protocol read is held until actual handler settlement frees the slot.
        let next = controller(services)
        var reply: HostReply?
        while services.started == 1 {
            next.receive(request("live:1")) { reply = $0 }
            await Task.yield()
        }
        while services.pending.isEmpty { await Task.yield() }
        services.finish()
        while reply?.ok != true { await Task.yield() }
        #expect(oldReplies.isEmpty)
        owner.close()
    }

    @Test("Feature navigation keeps calls live until native view teardown, then cancels late delivery", .timeLimit(.minutes(1)))
    func featureNavigationCancellation() async {
        let owner = ExtensionHostCallOwner(capacity: 2)
        let services = HeldHostServices(owner: owner)
        let origin = URL(string: "https://fixture.invalid")!
        let first = WebExtensionController(origin: origin, page: origin, services: services,
                                           navigateFeature: { $0.path == "/destination" })
        var oldReplies: [HostReply] = []
        first.receive(request("outgoing:1")) { oldReplies.append($0) }
        while services.pending.isEmpty { await Task.yield() }
        #expect(first.activateFeature(at: origin.appendingPathComponent("destination"), navigationType: .linkActivated))
        // A native unsaved-draft decision may keep this document selected after the link.
        var sameDocument = request("still-selected:1")
        sameDocument["id"] = 2
        first.receive(sameDocument) { oldReplies.append($0) }
        let deadline = ContinuousClock.now.advanced(by: .seconds(2))
        while services.pending.count < 2, ContinuousClock.now < deadline { await Task.yield() }
        #expect(services.pending.count == 2)
        first.detach(WKWebView(frame: .zero))
        while !services.cancelled { await Task.yield() }
        while !services.pending.isEmpty { services.finish() }
        let next = controller(services)
        var reply: HostReply?
        // Retired noncooperative handlers retain capacity until their actual settlement.
        let settled = ContinuousClock.now.advanced(by: .seconds(2))
        while services.started < 3, ContinuousClock.now < settled {
            next.receive(request("destination:1")) { if $0.ok { reply = $0 } }
            await Task.yield()
        }
        guard !services.pending.isEmpty else {
            Issue.record("destination was not admitted after outgoing settlement")
            owner.close()
            return
        }
        services.finish()
        while reply == nil { await Task.yield() }
        #expect(reply?.ok == true)
        #expect(oldReplies.isEmpty)
        owner.close()
    }

    @Test("Deadline cancellation retains the charge of a handler that ignores cancellation", .timeLimit(.minutes(1)))
    func deadlineCapacity() async {
        let expiry = AsyncStream<Void>.makeStream()
        let owner = ExtensionHostCallOwner(capacity: 1, pause: {
            var iterator = expiry.stream.makeAsyncIterator()
            _ = await iterator.next()
        })
        let services = HeldHostServices(owner: owner)
        let first = controller(services)
        first.receive(request("held:1")) { _ in }
        while services.pending.isEmpty { await Task.yield() }
        expiry.continuation.yield(())
        while !services.cancelled { await Task.yield() }
        var refusal: HostReply?
        // Keep the replacement controller alive for its document's delivery.
        let next = controller(services)
        next.receive(request("replacement:1")) { refusal = $0 }
        while refusal == nil { await Task.yield() }
        withExtendedLifetime(next) { #expect(refusal?.ok == false) }
        #expect(services.started == 1)
        #expect(!services.pending.isEmpty)
        services.finish()
        owner.close()
        expiry.continuation.finish()
    }

    @Test("Final close cancels but does not pretend a noncooperative call has settled", .timeLimit(.minutes(1)))
    func finalClose() async {
        let owner = ExtensionHostCallOwner(capacity: 1)
        let services = HeldHostServices(owner: owner)
        let first = controller(services)
        first.receive(request("held:1")) { _ in }
        while services.pending.isEmpty { await Task.yield() }
        owner.close()
        while !services.cancelled { await Task.yield() }
        #expect(!services.pending.isEmpty)
        let next = controller(services)
        next.receive(request("closed:1")) { _ in Issue.record("closed owner delivered a reply") }
        #expect(services.started == 1)
        services.finish()
    }

    @Test("A cancel key from another document cannot cancel its neighbour, and close stays terminal")
    func keyAndClose() async {
        let owner = ExtensionHostCallOwner(capacity: 1)
        let services = HeldHostServices(owner: owner)
        let generation = owner.open()
        var replies: [HostReply] = []
        owner.receive(request("right"), generation: generation, services: services) { replies.append($0) }
        while services.pending.isEmpty { await Task.yield() }
        owner.receive(["lwyHost": ExtensionHostProtocol.version, "kind": "cancel", "id": 1, "callKey": "wrong"],
                      generation: generation, services: services) { replies.append($0) }
        services.finish()
        while replies.isEmpty { await Task.yield() }
        #expect(replies.first?.ok == true)
        #expect(replies.first?.callKey == "right")
        owner.close()
        owner.receive(request("closed"), generation: owner.open(), services: services) { replies.append($0) }
        #expect(services.started == 1)
    }
}

/// The real URLSession transport is held by an inert protocol, never by a network service.
private final class HeldURLProtocol: URLProtocol, @unchecked Sendable {
    static let started = AsyncStream<Void>.makeStream()
    static let stopped = AsyncStream<Void>.makeStream()
    override static func canInit(with _: URLRequest) -> Bool { true }
    override static func canonicalRequest(for request: URLRequest) -> URLRequest { request }
    override func startLoading() {
        if request.url?.path.hasSuffix("/token") == true {
            let response = HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil, headerFields: nil)!
            client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
            client?.urlProtocol(self, didLoad: Data(#"{"token":"synthetic-scoped","expires_in":3600}"#.utf8))
            client?.urlProtocolDidFinishLoading(self)
        } else {
            Self.started.continuation.yield(())
        }
    }

    override func stopLoading() {
        if request.url?.path.hasSuffix("/token") != true { Self.stopped.continuation.yield(()) }
    }
}

@Suite("Native controller cancellation reaches the actual daemon HTTP transport", .serialized)
@MainActor
struct NativeHTTPHostCancellationTests {
    @Test("A page cancel closes its held URLSession exchange through the attachment")
    func httpCancellation() async {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [HeldURLProtocol.self]
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let origin = URL(string: "https://fixture.invalid")!
        let host = ExtensionHostAttachment(connection: ClientConnection(baseURL: origin, token: "synthetic-primary"),
                                           cache: ExtensionCache(root: root),
                                           transport: DaemonTransport.standard(configuration: configuration), now: Date.init)
        let controller = WebExtensionController(origin: origin, page: origin, services: host.services(for: "fixture"))
        var replies: [HostReply] = []
        controller.receive(["lwyHost": ExtensionHostProtocol.version, "kind": "request", "id": 1,
                            "callKey": "http:1", "method": "call", "args": ["/api/held", [:]]]) { replies.append($0) }
        var starts = HeldURLProtocol.started.stream.makeAsyncIterator()
        _ = await starts.next()
        controller.receive(["lwyHost": ExtensionHostProtocol.version, "kind": "cancel", "id": 1,
                            "callKey": "http:1"]) { replies.append($0) }
        var stops = HeldURLProtocol.stopped.stream.makeAsyncIterator()
        _ = await stops.next()
        #expect(replies.isEmpty)
        host.callOwner.close()
    }
}

@MainActor
private final class HeldRetryDaemon {
    var minted = 0
    var reads = 0
    var hold = false
    var pending: CheckedContinuation<(Data, URLResponse), Never>?

    func answer(_ request: URLRequest, status: Int, body: String) -> (Data, URLResponse) {
        (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil, headerFields: nil)!)
    }

    func transport(_ request: URLRequest) async -> (Data, URLResponse) {
        if request.url?.path.hasSuffix("/token") == true {
            minted += 1
            return answer(request, status: 200, body: #"{"token":"synthetic-scoped","expires_in":3600}"#)
        }
        reads += 1
        if hold {
            hold = false
            return await withCheckedContinuation { pending = $0 }
        }
        return answer(request, status: 200, body: "current")
    }
}

@Suite("Native cancelled reads do not start another authentication attempt")
@MainActor
struct NativeCancelledRetryTests {
    @Test("A cancelled reused-token response cannot trigger a 401 mint/retry", .timeLimit(.minutes(1)))
    func cancelledRetry() async throws {
        let origin = URL(string: "https://fixture.invalid")!
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let daemon = HeldRetryDaemon()
        let host = ExtensionHostAttachment(connection: ClientConnection(baseURL: origin, token: "synthetic-primary"),
                                           cache: ExtensionCache(root: root), transport: daemon.transport, now: Date.init)
        _ = try await host.call(extension: "fixture", path: "/api/current", init: HostCallInit())
        daemon.hold = true
        let request = Task { try await host.call(extension: "fixture", path: "/api/held", init: HostCallInit()) }
        while daemon.pending == nil { await Task.yield() }
        request.cancel()
        daemon.pending?.resume(returning: daemon.answer(URLRequest(url: origin), status: 401, body: ""))
        daemon.pending = nil
        await #expect(throws: CancellationError.self) { _ = try await request.value }
        #expect(daemon.minted == 1)
        #expect(daemon.reads == 2)
        host.callOwner.close()
    }
}

@MainActor
final class ConnectionReplacementDaemon {
    var pending: [(URLRequest, CheckedContinuation<(Data, URLResponse), Never>)] = []
    var cancelled = 0
    var mintHeaders: [String] = []
    var callHeaders: [String] = []

    func response(_ request: URLRequest, _ body: String) -> (Data, URLResponse) {
        (Data(body.utf8), HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil, headerFields: nil)!)
    }

    func transport(_ request: URLRequest) async -> (Data, URLResponse) {
        let authorization = request.value(forHTTPHeaderField: "Authorization") ?? ""
        if request.url?.path.hasSuffix("/token") == true {
            mintHeaders.append(authorization)
            let token = authorization == "Bearer synthetic-A" ? "scoped-A" : "scoped-B"
            return response(request, "{\"token\":\"\(token)\",\"expires_in\":3600}")
        }
        if ["/api/current", "/api/held"].contains(request.url?.path) { callHeaders.append(authorization) }
        if request.url?.path == "/api/held" {
            return await withTaskCancellationHandler {
                await withCheckedContinuation { pending.append((request, $0)) }
            } onCancel: { Task { @MainActor [weak self] in self?.cancelled += 1 } }
        }
        return response(request, authorization)
    }

    func releaseFirst() {
        let (request, continuation) = pending.removeFirst()
        continuation.resume(returning: response(request, "obsolete"))
    }
}
