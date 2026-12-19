import Foundation
import LwyDaemon
@testable import LwyWorkspace
import Testing

/// The presentation of the Rust fixture (`Fixtures/host-wire.json`).
private let fixturePresentation = HostPresentation(
    currency: "system", hourCycle: "h23", language: "zh-CN", measurement: "metric", mode: .dark, palette: "tide",
    region: "CN", temperature: "system", timeZone: "Asia/Shanghai", weekStart: "monday"
)

/// Records what a page asked for; answers with fixed values.
@MainActor
private final class RecordingServices: ExtensionHostServices {
    var log: [String] = []
    var stored: [String: JSONValue] = [:]

    func presentation() -> HostPresentation { fixturePresentation }

    func call(path: String, init callInit: HostCallInit) async throws -> HostCallResult {
        let headers = (callInit.headers ?? [:]).map { "\($0.key)=\($0.value)" }.sorted().joined(separator: ",")
        log.append("call \(callInit.effectiveMethod) \(path) [\(headers)] \(callInit.body ?? "-")")
        return HostCallResult(status: 204, headers: [:], body: "")
    }

    func storeGet(key: String) async throws -> JSONValue? {
        log.append("get \(key)")
        return key == "missing" ? nil : .object(["key": .string(key)])
    }

    func storeSet(key: String, value: JSONValue) async throws {
        log.append("set \(key)")
        stored[key] = value
    }

    func storeDelete(key: String) async throws { log.append("delete \(key)") }
    func notify(title: String, body: String?) async throws { log.append("notify \(title) \(body ?? "-")") }

    func open(url: String) async throws {
        guard url.hasPrefix("https://") else { throw ExtensionHostError.refused("only public https URLs may be opened") }
        log.append("open \(url)")
    }

    func clipboardWrite(content: HostContent) async throws {
        try log.append("clipboard \(content.mime) \(content.data().count)")
    }

    func download(name: String, content: HostContent) async throws -> HostDownloadOutcome {
        try log.append("download \(name) \(content.mime) \(content.data().count)")
        return .saved
    }
}

/// `Fixtures/host-wire.json`: the wire values exactly as the Rust contract serializes them.
enum HostWireFixtures {
    static let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // LwyWorkspaceTests
        .deletingLastPathComponent() // Tests
        .deletingLastPathComponent() // LwyKit
        .appendingPathComponent("Fixtures/host-wire.json")

    static func load() throws -> [String: JSONValue] {
        try JSONDecoder().decode([String: JSONValue].self, from: Data(contentsOf: url))
    }

    /// One fixture's JSON bytes.
    static func data(_ name: String) throws -> Data {
        try JSONEncoder().encode(#require(load()[name]))
    }

    /// One fixture as a WebKit message body would arrive (Foundation objects).
    static func message(_ name: String) throws -> Any {
        try JSONSerialization.jsonObject(with: data(name))
    }
}

@Suite("Host protocol v1 over the WebKit channel")
@MainActor
struct ExtensionHostProtocolTests {
    private func request(_ id: Int, _ method: String, _ args: [Any]) -> [String: Any] {
        ["lwyHost": ExtensionHostProtocol.version, "kind": "request", "id": id, "method": method, "args": args]
    }

    @Test("Every method dispatches to its service and replies with its result")
    func roundTrip() async {
        let services = RecordingServices()
        let presentation = await ExtensionHostProtocol.dispatch(request(1, "presentation", []), services: services)
        #expect(presentation?.ok == true)
        #expect(presentation?.result == .object([
            "currency": .string("system"), "hourCycle": .string("h23"), "language": .string("zh-CN"),
            "measurement": .string("metric"), "mode": .string("dark"), "palette": .string("tide"),
            "region": .string("CN"), "temperature": .string("system"), "timeZone": .string("Asia/Shanghai"),
            "weekStart": .string("monday"),
        ]))

        let call = await ExtensionHostProtocol.dispatch(
            request(2, "call", ["/api/canteen/menu", ["method": "POST", "body": "{}"]]), services: services
        )
        #expect(call?.result == .object(["status": .number(204), "headers": .object([:]), "body": .string("")]))

        let got = await ExtensionHostProtocol.dispatch(request(3, "store.get", ["prefs"]), services: services)
        #expect(got?.result == .object(["key": .string("prefs")]))
        let missing = await ExtensionHostProtocol.dispatch(request(4, "store.get", ["missing"]), services: services)
        #expect(missing?.ok == true && missing?.result == nil)
        _ = await ExtensionHostProtocol.dispatch(request(5, "store.set", ["prefs", ["a": 1]]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(6, "store.delete", ["prefs"]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(7, "notify", ["Hello", "world"]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(8, "notify", ["Only title", NSNull()]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(9, "open", ["https://example.com/"]), services: services)
        let bare = await ExtensionHostProtocol.dispatch(request(10, "call", ["/api/x"]), services: services)
        #expect(bare?.id == 10)
        #expect(services.log == [
            "call POST /api/canteen/menu [] {}", "get prefs", "get missing", "set prefs",
            "delete prefs", "notify Hello world", "notify Only title -", "open https://example.com/",
            "call GET /api/x [] -",
        ])
        #expect(services.stored["prefs"] == .object(["a": .number(1)]))
    }

    @Test("Unknown methods, bad arguments, and refused opens answer with an error; non-requests are ignored")
    func refusals() async {
        let services = RecordingServices()
        let unknown = await ExtensionHostProtocol.dispatch(request(1, "eval", ["x"]), services: services)
        #expect(unknown?.ok == false)
        #expect(unknown?.error == "unknown host method")
        let badPath = await ExtensionHostProtocol.dispatch(request(2, "call", [42]), services: services)
        #expect(badPath?.error == "path must be a string")
        let badInit = await ExtensionHostProtocol.dispatch(request(3, "call", ["/api/x", ["method": 1]]), services: services)
        #expect(badInit?.ok == false)
        let scripted = await ExtensionHostProtocol.dispatch(request(4, "open", ["javascript:alert(1)"]), services: services)
        #expect(scripted?.error == "only public https URLs may be opened")
        #expect(services.log.isEmpty)
        let foreign = await ExtensionHostProtocol.dispatch(["kind": "request", "id": 4, "method": "call"], services: services)
        #expect(foreign == nil)
        let reply = await ExtensionHostProtocol.dispatch(
            ["lwyHost": ExtensionHostProtocol.version, "kind": "reply", "id": 5, "ok": true], services: services
        )
        #expect(reply == nil)
        #expect(await ExtensionHostProtocol.dispatch(Date(), services: services) == nil)
    }

    @Test("The delivery script carries one JSON message as the custom event's detail")
    func deliveryScript() throws {
        let script = try #require(WebExtensionController.deliveryScript(
            for: ExtensionHostProtocol.reply(id: 1, result: .string("x"))
        ))
        #expect(script.hasPrefix("window.dispatchEvent(new CustomEvent('lwy-host-message', { detail: {"))
        #expect(script.contains("\"lwyHost\":\"lwy.host.v1\""))
    }
}

/// The Swift host against the Rust contract's own serialization (`Fixtures/host-wire.json`).
@Suite("Host protocol parity with the Rust fixtures")
@MainActor
struct HostWireParityTests {
    @Test("Every fixture decodes with the generated types")
    func decodes() throws {
        let fixtures = try HostWireFixtures.load()
        #expect(fixtures["methods"] == .array(HostMethod.allCases.map { .string($0.rawValue) }))
        let presentation = try JSONDecoder().decode(HostPresentation.self, from: HostWireFixtures.data("presentation"))
        #expect(presentation == fixturePresentation)
        let call = try JSONDecoder().decode(HostRequest.self, from: HostWireFixtures.data("callRequest"))
        #expect(call.lwyHost == HostWire.hostProtocol && call.kind == .request && call.method == .call && call.id == 7)
        let callInit: HostCallInit = try #require(call.args.last).decode()
        #expect(callInit == HostCallInit(body: #"{"n":1}"#, headers: ["content-type": "application/json"], method: "PUT"))
        let set = try JSONDecoder().decode(HostRequest.self, from: HostWireFixtures.data("storeSetRequest"))
        #expect(set.method == .storeSet && set.args == [.string("draft"), .object(["n": .number(1)])])
        let reply = try JSONDecoder().decode(HostReply.self, from: HostWireFixtures.data("reply"))
        let result: HostCallResult = try #require(reply.result).decode()
        #expect(reply.ok && result == HostCallResult(status: 204, headers: [:], body: ""))
        let failure = try JSONDecoder().decode(HostReply.self, from: HostWireFixtures.data("failure"))
        #expect(!failure.ok && failure.error == "unknown host method" && failure.result == nil)
        let event = try JSONDecoder().decode(HostEventMessage.self, from: HostWireFixtures.data("event"))
        #expect(event.kind == .event)
        let daemonEvent: ExtensionEvent = try #require(event.event.data).decode()
        #expect(daemonEvent == ExtensionEvent(extension: "lab", type: .storeChanged, key: "draft"))
        #expect(event.event.type == daemonEvent.type.rawValue)
    }

    @Test("Rust's requests dispatch to the right service, and Swift's replies equal Rust's as JSON")
    func dispatchParity() async throws {
        let fixtures = try HostWireFixtures.load()
        let services = RecordingServices()

        let callReply = try #require(await ExtensionHostProtocol.dispatch(HostWireFixtures.message("callRequest"),
                                                                          services: services))
        #expect(services.log == [#"call PUT /api/ext/lab/store/draft [content-type=application/json] {"n":1}"#])
        #expect(try JSONValue(encoding: callReply) == fixtures["reply"])

        let setReply = try #require(await ExtensionHostProtocol.dispatch(HostWireFixtures.message("storeSetRequest"),
                                                                         services: services))
        #expect(services.stored["draft"] == .object(["n": .number(1)]))
        #expect(try JSONValue(encoding: setReply) == JSONValue(encoding: ExtensionHostProtocol.reply(id: 8, result: nil)))

        let unknown: [String: Any] = ["lwyHost": HostWire.hostProtocol, "kind": "request", "id": 9, "method": "eval",
                                      "args": []]
        let failure = try #require(await ExtensionHostProtocol.dispatch(unknown, services: services))
        #expect(try JSONValue(encoding: failure) == fixtures["failure"])

        let presentation = try #require(await ExtensionHostProtocol.dispatch(
            ["lwyHost": HostWire.hostProtocol, "kind": "request", "id": 1, "method": "presentation", "args": []],
            services: services
        ))
        #expect(presentation.result == fixtures["presentation"])

        let event = try ExtensionHostProtocol.event(ExtensionEvent(extension: "lab", type: .storeChanged, key: "draft"))
        #expect(try JSONValue(encoding: event) == fixtures["event"])
    }

    @Test("Rust's clipboard and download requests reach the services decoded, and the reply equals Rust's")
    func effectsParity() async throws {
        let fixtures = try HostWireFixtures.load()
        let services = RecordingServices()
        let copied = try #require(await ExtensionHostProtocol.dispatch(HostWireFixtures.message("clipboardRequest"),
                                                                       services: services))
        #expect(copied.ok && copied.result == nil)
        let saved = try #require(await ExtensionHostProtocol.dispatch(HostWireFixtures.message("downloadRequest"),
                                                                      services: services))
        #expect(try JSONValue(encoding: saved) == fixtures["downloadReply"])
        // "copied text" is 11 UTF-8 bytes; the PNG signature fixture decodes to 8.
        #expect(services.log == ["clipboard text/plain 11", "download qr.png image/png 8"])
    }

    @Test("Content and names outside the contract are refused before any service runs")
    func effectRefusals() async {
        let services = RecordingServices()
        let message = { (id: Int, method: String, args: [Any]) -> [String: Any] in
            ["lwyHost": HostWire.hostProtocol, "kind": "request", "id": id, "method": method, "args": args]
        }
        let cases: [([String: Any], String)] = [
            (message(1, "clipboard.write", [["text": "x"]]), "content must be an object"),
            (message(2, "clipboard.write", [["mime": "x", "text": "x"]]), "content mime must be a media type"),
            (message(3, "clipboard.write", [["mime": "text/plain", "text": "x", "base64": "eA=="]]),
             "content must carry exactly one of text or base64"),
            (message(4, "clipboard.write", [["mime": "image/png", "base64": "%%%"]]), "content base64 is not valid"),
            (message(5, "download", ["../x", ["mime": "text/plain", "text": "x"]]), "name must be a plain file name"),
            (message(6, "download", ["", ["mime": "text/plain", "text": "x"]]), "name must be a plain file name"),
        ]
        for (request, error) in cases {
            let reply = await ExtensionHostProtocol.dispatch(request, services: services)
            #expect(reply?.ok == false)
            #expect(reply?.error == error)
        }
        #expect(services.log.isEmpty)
    }

    @Test("Dispatch handles exactly the generated method set")
    func methodSet() async throws {
        let arguments: [HostMethod: [Any]] = [
            .presentation: [], .call: ["/api/x"], .storeGet: ["k"], .storeSet: ["k", 1], .storeDelete: ["k"],
            .notify: ["t"], .open: ["https://example.com/"],
            .clipboardWrite: [["mime": "text/plain", "text": "x"]],
            .download: ["x.txt", ["mime": "text/plain", "text": "x"]],
        ]
        #expect(Set(arguments.keys) == Set(HostMethod.allCases))
        for (index, method) in HostMethod.allCases.enumerated() {
            let services = RecordingServices()
            let message: [String: Any] = ["lwyHost": HostWire.hostProtocol, "kind": "request", "id": index + 1,
                                          "method": method.rawValue, "args": arguments[method] ?? []]
            let reply = try #require(await ExtensionHostProtocol.dispatch(message, services: services))
            #expect(reply.ok, "\(method.rawValue) did not dispatch")
            #expect(reply.id == UInt64(index + 1))
            #expect(services.log.count == (method == .presentation ? 0 : 1), "\(method.rawValue) reached no service")
        }
    }
}
