import Foundation
import LwyDaemon
@testable import LwyWorkspace
import Testing

/// A fake daemon for the event stream: mints scoped tokens and answers each stream request with
/// the next scripted answer.
@MainActor
private final class EventDaemon {
    enum Answer {
        /// 200 `text/event-stream` with these chunks, then the end of the answer.
        case events([String])
        /// 200 `text/event-stream` that stays open until the test ends it.
        case open
        /// A refusal with this status and body.
        case status(Int, String)
        /// No answer at all.
        case unreachable
    }

    var answers: [Answer] = []
    var streamRequests: [URLRequest] = []
    var minted = 0
    var pauses: [Duration] = []
    /// The open answer's continuation, kept so the stream stays open.
    var held: AsyncThrowingStream<Data, any Error>.Continuation?
    var heldEnded = false

    func transport(_ request: URLRequest) async throws -> (Data, URLResponse) {
        guard request.url?.path == "/api/ext/lab/token", request.httpMethod == "POST" else {
            return (Data(), response(request, 404, type: "text/plain"))
        }
        minted += 1
        return (Data(#"{"token":"scoped-\#(minted)","expires_in":3600}"#.utf8), response(request, 200))
    }

    func stream(_ request: URLRequest) async throws -> (URLResponse, AsyncThrowingStream<Data, any Error>) {
        streamRequests.append(request)
        let answer = answers.isEmpty ? .unreachable : answers.removeFirst()
        switch answer {
        case let .events(chunks):
            let body = AsyncThrowingStream<Data, any Error> { continuation in
                for chunk in chunks {
                    continuation.yield(Data(chunk.utf8))
                }
                continuation.finish()
            }
            return (response(request, 200, type: "text/event-stream"), body)
        case .open:
            let (body, continuation) = AsyncThrowingStream<Data, any Error>.makeStream()
            continuation.onTermination = { _ in Task { @MainActor in self.heldEnded = true } }
            held = continuation
            continuation.yield(Data(": connected\n\n".utf8))
            return (response(request, 200, type: "text/event-stream"), body)
        case let .status(status, body):
            let stream = AsyncThrowingStream<Data, any Error> { continuation in
                continuation.yield(Data(body.utf8))
                continuation.finish()
            }
            return (response(request, status), stream)
        case .unreachable:
            throw URLError(.cannotConnectToHost)
        }
    }

    private func response(_ request: URLRequest, _ status: Int, type: String = "application/json") -> HTTPURLResponse {
        HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil, headerFields: ["Content-Type": type])!
    }

    static func changed(_ extensionID: String, key: String) -> String {
        "event: store.changed\ndata: {\"extension\":\"\(extensionID)\",\"type\":\"store.changed\",\"key\":\"\(key)\"}\n\n"
    }
}

@Suite("Extension events: the daemon's stream reaches the page")
@MainActor
struct ExtensionEventsTests {
    private static let base = URL(string: "http://127.0.0.1:3456")!

    private func host(_ daemon: EventDaemon, connected: Bool = true) -> ExtensionHostAttachment {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-ext-events-\(ProcessInfo.processInfo.processIdentifier)", isDirectory: true)
        let host = ExtensionHostAttachment(
            connection: connected ? ClientConnection(baseURL: Self.base, token: "primary") : nil,
            cache: ExtensionCache(root: root),
            transport: { try await daemon.transport($0) },
            streamTransport: { try await daemon.stream($0) },
            now: Date.init
        )
        host.pause = { duration in await MainActor.run { daemon.pauses.append(duration) } }
        return host
    }

    /// The first `count` events of `lab` (fewer when the stream ends); `host` stays alive meanwhile,
    /// as the session keeps its attachment.
    private func collect(_ host: ExtensionHostAttachment, count: Int) async -> [ExtensionEvent] {
        await collect(host.events(for: "lab"), count: count, keeping: host)
    }

    private func collect(_ stream: AsyncStream<ExtensionEvent>, count: Int,
                         keeping host: ExtensionHostAttachment) async -> [ExtensionEvent] {
        var out: [ExtensionEvent] = []
        for await event in stream {
            out.append(event)
            if out.count == count { break }
        }
        withExtendedLifetime(host) {}
        return out
    }

    @Test("Known events for the page's extension are forwarded; comments, other extensions, and unknown names are not")
    func forwardsEvents() async throws {
        let daemon = EventDaemon()
        daemon.answers = [.events([
            ": keep-alive\n\n",
            EventDaemon.changed("other", key: "x"),
            "event: something.else\ndata: {}\n\n",
            // One event split across chunks anywhere, with CRLF line ends.
            "event: store.changed\r\ndata: {\"extension\":\"lab\",\"ty", "pe\":\"store.changed\",\"key\":\"draft\"}\r\n\r\n",
        ]), .events([EventDaemon.changed("lab", key: "second")])]
        let events = await collect(host(daemon), count: 2)
        #expect(events == [ExtensionEvent(extension: "lab", type: .storeChanged, key: "draft"),
                           ExtensionEvent(extension: "lab", type: .storeChanged, key: "second")])
        let request = try #require(daemon.streamRequests.first)
        #expect(request.url?.path == "/api/ext/lab/events")
        #expect(request.url?.query == "token=scoped-1")
        #expect(request.value(forHTTPHeaderField: "Authorization") == nil, "the scoped token rides in the query only")
        #expect(request.value(forHTTPHeaderField: "Accept") == "text/event-stream")
        #expect(daemon.minted == 1, "the second connection reuses the live scoped token")
        // The first stream delivered an event, so the reconnect waits the shortest delay.
        #expect(daemon.pauses.first == .seconds(1))
    }

    @Test("A refused scoped token is minted once more and the stream reconnects")
    func remintsOn401() async {
        let daemon = EventDaemon()
        daemon.answers = [
            .status(401, #"{"code":"unauthorized","message":"unknown token"}"#),
            .events([EventDaemon.changed("lab", key: "draft")]),
        ]
        let events = await collect(host(daemon), count: 1)
        #expect(events.map(\.key) == ["draft"])
        #expect(daemon.minted == 2)
        #expect(daemon.streamRequests.prefix(2).map { $0.url?.query } == ["token=scoped-1", "token=scoped-2"])
    }

    @Test("Reconnects back off and stop after a bounded run of failures, ending the stream")
    func boundedRetries() async {
        let daemon = EventDaemon()
        daemon.answers = [.status(503, #"{"code":"unavailable","message":"busy"}"#)]
        let events = await collect(host(daemon), count: 1)
        #expect(events.isEmpty)
        #expect(daemon.streamRequests.count == ExtensionEventRetry.maxConsecutiveFailures)
        #expect(daemon.pauses == [1, 2, 4, 8, 16, 30, 30].map { Duration.seconds($0) })
    }

    @Test("A connection change ends an open stream and its daemon connection")
    func connectionChangeEnds() async {
        let daemon = EventDaemon()
        daemon.answers = [.open]
        let host = host(daemon)
        let stream = host.events(for: "lab")
        let consumer = Task { await collect(stream, count: 1, keeping: host) }
        while daemon.held == nil {
            await Task.yield()
        }
        host.connectionDidChange(to: nil)
        #expect(await consumer.value.isEmpty)
        while !daemon.heldEnded {
            await Task.yield()
        }
        #expect(daemon.streamRequests.count == 1)
    }

    @Test("Without a connection the stream ends at once")
    func offline() async {
        let daemon = EventDaemon()
        #expect(await collect(host(daemon, connected: false), count: 1).isEmpty)
        #expect(daemon.streamRequests.isEmpty)
    }
}

/// Services whose only behavior is a scripted event stream.
@MainActor
private final class EventServices: ExtensionHostServices {
    let stream: AsyncStream<ExtensionEvent>
    init(_ stream: AsyncStream<ExtensionEvent>) { self.stream = stream }
    func presentation() -> HostPresentation { HostPresentation() }
    func call(path _: String, init _: HostCallInit) async throws -> HostCallResult {
        HostCallResult(status: 204, headers: [:], body: "")
    }

    func storeGet(key _: String) async throws -> JSONValue? { nil }
    func storeSet(key _: String, value _: JSONValue) async throws {}
    func storeDelete(key _: String) async throws {}
    func notify(title _: String, body _: String?) async throws {}
    func open(url _: String) async throws {}
    func clipboardWrite(content _: HostContent) async throws {}
    func download(name _: String, content _: HostContent) async throws -> HostDownloadOutcome { .cancelled }
    func events() -> AsyncStream<ExtensionEvent> { stream }
}

@Suite("Hosted extension web view: event forwarding")
@MainActor
struct WebExtensionEventForwardingTests {
    @Test("Each daemon event is delivered to the page as the host event Rust specifies")
    func forwards() async throws {
        let event = ExtensionEvent(extension: "lab", type: .storeChanged, key: "draft")
        let services = EventServices(AsyncStream { continuation in
            continuation.yield(event)
            continuation.yield(ExtensionEvent(extension: "lab", type: .storeChanged))
            continuation.finish()
        })
        let scripts = Box<[String]>([])
        await WebExtensionController.forwardEvents(from: services) { scripts.value.append($0) }.value
        #expect(scripts.value.count == 2)
        let prefix = "window.dispatchEvent(new CustomEvent('lwy-host-message', { detail: "
        let first = try #require(scripts.value.first)
        #expect(first.hasPrefix(prefix) && first.hasSuffix(" }));"))
        let detail = first.dropFirst(prefix.count).dropLast(" }));".count)
        let delivered = try JSONDecoder().decode(JSONValue.self, from: Data(detail.utf8))
        #expect(try delivered == HostWireFixtures.load()["event"])
    }

    @Test("Detaching the page cancels the forwarding and ends the event stream")
    func detachEnds() async {
        let ended = Box(false)
        let (stream, continuation) = AsyncStream<ExtensionEvent>.makeStream()
        continuation.onTermination = { _ in Task { @MainActor in ended.value = true } }
        let web = WebExtensionController(origin: URL(string: "http://127.0.0.1:3456")!,
                                         page: URL(string: "http://127.0.0.1:3456/ext/lab/")!,
                                         services: EventServices(stream), openExternal: { _ in })
        let view = web.makeWebView()
        web.detach(view)
        while !ended.value {
            await Task.yield()
        }
        #expect(ended.value)
    }
}

/// A main-actor value shared with a closure.
@MainActor
private final class Box<Value> {
    var value: Value
    init(_ value: Value) { self.value = value }
}
