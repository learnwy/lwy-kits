import Foundation
@testable import LwyWorkspace
import Testing

/// Records what a page asked for; answers with fixtures.
@MainActor
private final class RecordingServices: ExtensionHostServices {
    var log: [String] = []

    func presentation() -> [String: String] { ["mode": "dark", "palette": "tide", "language": "en"] }

    func call(path: String, init callInit: ExtensionHostCallInit) async throws -> ExtensionHostCallResult {
        log.append("call \(callInit.method) \(path)")
        return ExtensionHostCallResult(status: 200, headers: ["content-type": "text/plain"], body: "ok \(path)")
    }

    func storeGet(key: String) async throws -> Any? {
        log.append("get \(key)")
        return key == "missing" ? nil : ["key": key]
    }

    func storeSet(key: String, value: Any?) async throws { log.append("set \(key) \(String(describing: value))") }
    func storeDelete(key: String) async throws { log.append("delete \(key)") }
    func notify(title: String, body: String?) async throws { log.append("notify \(title) \(body ?? "-")") }

    func open(url: String) async throws {
        guard url.hasPrefix("https://") else { throw ExtensionHostError.refused("only public https URLs may be opened") }
        log.append("open \(url)")
    }
}

@Suite("Host protocol v1 over the WebKit channel")
@MainActor
struct ExtensionHostProtocolTests {
    private func request(_ id: Int, _ method: String, _ args: [Any]) -> [String: Any] {
        ["lwyHost": ExtensionHostProtocol.version, "kind": "request", "id": id, "method": method, "args": args]
    }

    @Test("Every method dispatches to its service and replies with its result")
    func roundTrip() async throws {
        let services = RecordingServices()
        let presentation = await ExtensionHostProtocol.dispatch(request(1, "presentation", []), services: services)
        #expect(presentation?["ok"] as? Bool == true)
        #expect((presentation?["result"] as? [String: String])?["palette"] == "tide")

        let call = await ExtensionHostProtocol.dispatch(
            request(2, "call", ["/api/canteen/menu", ["method": "POST", "body": "{}"]]), services: services
        )
        let result = try #require(call?["result"] as? [String: Any])
        #expect(result["status"] as? Int == 200)
        #expect(result["body"] as? String == "ok /api/canteen/menu")

        let got = await ExtensionHostProtocol.dispatch(request(3, "store.get", ["prefs"]), services: services)
        #expect((got?["result"] as? [String: String]) == ["key": "prefs"])
        let missing = await ExtensionHostProtocol.dispatch(request(4, "store.get", ["missing"]), services: services)
        #expect(missing?["ok"] as? Bool == true && missing?["result"] == nil)
        _ = await ExtensionHostProtocol.dispatch(request(5, "store.set", ["prefs", ["a": 1]]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(6, "store.delete", ["prefs"]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(7, "notify", ["Hello", "world"]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(8, "notify", ["Only title", NSNull()]), services: services)
        _ = await ExtensionHostProtocol.dispatch(request(9, "open", ["https://example.com/"]), services: services)
        #expect(services.log == [
            "call POST /api/canteen/menu", "get prefs", "get missing", "set prefs Optional([\"a\": 1])",
            "delete prefs", "notify Hello world", "notify Only title -", "open https://example.com/",
        ])
    }

    @Test("Unknown methods, bad arguments, and refused opens answer with an error; non-requests are ignored")
    func refusals() async {
        let services = RecordingServices()
        let unknown = await ExtensionHostProtocol.dispatch(request(1, "eval", ["x"]), services: services)
        #expect(unknown?["ok"] as? Bool == false)
        #expect(unknown?["error"] as? String == "unknown host method")
        let badPath = await ExtensionHostProtocol.dispatch(request(2, "call", [42]), services: services)
        #expect(badPath?["error"] as? String == "path must be a string")
        let scripted = await ExtensionHostProtocol.dispatch(request(3, "open", ["javascript:alert(1)"]), services: services)
        #expect(scripted?["error"] as? String == "only public https URLs may be opened")
        #expect(services.log.isEmpty)
        let foreign = await ExtensionHostProtocol.dispatch(["kind": "request", "id": 4, "method": "call"], services: services)
        #expect(foreign == nil)
        let reply = await ExtensionHostProtocol.dispatch(
            ["lwyHost": ExtensionHostProtocol.version, "kind": "reply", "id": 5, "ok": true], services: services
        )
        #expect(reply == nil)
        #expect(ExtensionHostProtocol.event(type: "store.changed", data: ["key": "prefs"])["kind"] as? String == "event")
    }

    @Test("The delivery script carries one JSON message as the custom event's detail")
    func deliveryScript() throws {
        let script = try #require(WebExtensionController.deliveryScript(for: ExtensionHostProtocol.reply(id: 1, result: "x")))
        #expect(script.hasPrefix("window.dispatchEvent(new CustomEvent('lwy-host-message', { detail: {"))
        #expect(script.contains("\"lwyHost\":\"lwy.host.v1\""))
    }
}
