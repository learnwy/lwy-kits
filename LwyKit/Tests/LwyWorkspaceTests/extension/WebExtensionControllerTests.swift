import Foundation
import LwyUI
@testable import LwyWorkspace
import Testing
import WebKit

@MainActor
private final class NoServices: ExtensionHostServices {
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
}

@Suite("Hosted extension web view: navigation policy")
@MainActor
struct WebExtensionControllerTests {
    private let origin = URL(string: "http://127.0.0.1:3456")!

    private func controller() -> WebExtensionController {
        WebExtensionController(origin: origin, page: URL(string: "http://127.0.0.1:3456/canteen-app?embedded=1")!,
                               services: NoServices(), openExternal: { _ in })
    }

    @Test("The daemon origin is navigable, an activated public https link opens outside, the rest is blocked")
    func routes() {
        struct Case {
            let raw: String?
            let type: WKNavigationType
            let expected: BundledReaderRoute
        }
        let web = controller()
        let cases = [
            Case(raw: "http://127.0.0.1:3456/canteen-app?embedded=1&mode=dark", type: .other, expected: .document),
            Case(raw: "http://127.0.0.1:3456/api/canteen/menu", type: .other, expected: .document),
            Case(raw: "http://127.0.0.1:3456/ext/performance-course/", type: .linkActivated, expected: .document),
            Case(raw: "http://127.0.0.1:3456/", type: .other, expected: .document),
            Case(raw: "http://127.0.0.1/", type: .other, expected: .blocked),
            Case(raw: "http://127.0.0.1:7801/", type: .other, expected: .blocked),
            Case(raw: "https://127.0.0.1:3456/", type: .other, expected: .blocked),
            Case(raw: "https://example.com/docs", type: .linkActivated, expected: .externalLink),
            Case(raw: "https://example.com/docs", type: .other, expected: .blocked),
            Case(raw: "http://example.com/", type: .linkActivated, expected: .blocked),
            Case(raw: "https://user:pw@example.com/", type: .linkActivated, expected: .blocked),
            Case(raw: "javascript:alert(1)", type: .linkActivated, expected: .blocked),
            Case(raw: "file:///etc/passwd", type: .other, expected: .blocked),
            Case(raw: nil, type: .other, expected: .blocked),
        ]
        for item in cases {
            let url = item.raw.flatMap { URL(string: $0) }
            #expect(web.route(for: url, navigationType: item.type) == item.expected, "\(item.raw ?? "nil")")
        }
    }

    @Test("Offline, only file URLs inside the cached bundle are navigable")
    func fileRoot() {
        let root = URL(fileURLWithPath: "/Cache/lab/abc", isDirectory: true)
        let web = WebExtensionController(origin: root, page: root.appendingPathComponent("algorithm-lab.html"),
                                         services: NoServices(), fileRoot: root, openExternal: { _ in })
        #expect(web.route(for: root.appendingPathComponent("algorithm-lab.html?embedded=1"), navigationType: .other) == .document)
        #expect(web.route(for: root.appendingPathComponent("assets/app.js"), navigationType: .other) == .document)
        #expect(web.route(for: URL(fileURLWithPath: "/Cache/lab/abcd/x.html"), navigationType: .other) == .blocked)
        #expect(web.route(for: URL(fileURLWithPath: "/Cache/lab/abc/../other/x.html"), navigationType: .other) == .blocked)
        #expect(web.route(for: URL(fileURLWithPath: "/etc/hosts"), navigationType: .other) == .blocked)
        let online = controller()
        #expect(online.route(for: root.appendingPathComponent("algorithm-lab.html"), navigationType: .other) == .blocked,
                "without a file root no file URL is navigable")
    }

    @Test("Applying the same page is a no-op and a new page replaces it")
    func apply() {
        let web = controller()
        let same = web.page
        let view = web.makeWebView()
        defer { web.detach(view) }
        web.apply(page: same, to: view)
        #expect(web.page == same)
        let next = URL(string: "http://127.0.0.1:3456/canteen-app?embedded=1&mode=light")!
        web.apply(page: next, to: view)
        #expect(web.page == next)
    }

    @Test("The web view keeps no website data and exposes the host handler")
    func configuration() {
        let web = controller()
        let view = web.makeWebView()
        defer { web.detach(view) }
        #expect(!view.configuration.websiteDataStore.isPersistent)
        #expect(view.navigationDelegate === web)
        #expect(view.uiDelegate === web, "page dialogs reach the controller")
        web.detach(view)
        #expect(view.uiDelegate == nil)
    }
}

@Suite("Hosted extension web view: page dialogs")
@MainActor
struct WebExtensionDialogTests {
    /// Records each dialog it is asked to show and answers with `reply`.
    @MainActor
    private final class Presenter {
        var shown: [WebDialog] = []
        var reply: WebDialogAnswer = .accepted(text: nil)
        /// Holds the presenter open until `release` is called, to overlap a second dialog.
        var gate: CheckedContinuation<Void, Never>?
        var holds = false

        func present(_ dialog: WebDialog) async -> WebDialogAnswer {
            shown.append(dialog)
            if holds { await withCheckedContinuation { gate = $0 } }
            return reply
        }
    }

    private let origin = URL(string: "http://127.0.0.1:3456")!

    private func controller(_ presenter: Presenter, fileRoot: URL? = nil) -> WebExtensionController {
        WebExtensionController(origin: fileRoot ?? origin, page: (fileRoot ?? origin).appendingPathComponent("page"),
                               services: NoServices(), fileRoot: fileRoot, openExternal: { _ in },
                               presentDialog: { dialog, _ in await presenter.present(dialog) })
    }

    @Test("Dialogs from the page's origin or cached bundle are admitted; other frames are not")
    func admission() {
        let web = controller(Presenter())
        #expect(web.admitsDialog(from: URL(string: "http://127.0.0.1:3456/canteen-app")))
        #expect(!web.admitsDialog(from: URL(string: "https://ads.example/frame")))
        #expect(!web.admitsDialog(from: URL(string: "http://127.0.0.1:7801/")))
        #expect(!web.admitsDialog(from: nil))
        let root = URL(fileURLWithPath: "/Cache/bundles/abc", isDirectory: true)
        let offline = controller(Presenter(), fileRoot: root)
        #expect(offline.admitsDialog(from: root.appendingPathComponent("index.html")))
        #expect(!offline.admitsDialog(from: URL(fileURLWithPath: "/etc/hosts")))
    }

    @Test("A confirm shows OK and Cancel and returns the answer; an alert only acknowledges")
    func confirmAndAlert() async {
        let presenter = Presenter()
        let web = controller(presenter)
        let page = URL(string: "http://127.0.0.1:3456/agents")
        #expect(await web.answer(.confirm(message: "Delete?"), from: page, over: nil) == .accepted(text: nil))
        presenter.reply = .cancelled
        #expect(await web.answer(.confirm(message: "Delete?"), from: page, over: nil) == .cancelled)
        _ = await web.answer(.alert(message: "Saved"), from: page, over: nil)
        #expect(presenter.shown == [.confirm(message: "Delete?"), .confirm(message: "Delete?"), .alert(message: "Saved")])
        #expect(WebDialog.confirm(message: "x").buttonKeys == [.workspaceDialogOK, .workspaceDialogCancel])
        #expect(WebDialog.alert(message: "x").buttonKeys == [.workspaceDialogOK])
        #expect(WebDialog.prompt(message: "x", defaultText: nil).buttonKeys.count == 2)
    }

    @Test("A foreign frame's dialog is declined without showing anything")
    func foreignFrame() async {
        let presenter = Presenter()
        let web = controller(presenter)
        #expect(await web.answer(.confirm(message: "Pay?"), from: URL(string: "https://ads.example/"), over: nil) == .cancelled)
        #expect(presenter.shown.isEmpty)
    }

    @Test("A second dialog while one is shown is declined; the next one after it shows")
    func oneAtATime() async {
        let presenter = Presenter()
        presenter.holds = true
        let web = controller(presenter)
        let page = URL(string: "http://127.0.0.1:3456/agents")
        let first = Task { await web.answer(.confirm(message: "one"), from: page, over: nil) }
        while presenter.gate == nil {
            await Task.yield()
        }
        #expect(await web.answer(.confirm(message: "two"), from: page, over: nil) == .cancelled)
        presenter.holds = false
        presenter.gate?.resume()
        #expect(await first.value == .accepted(text: nil))
        #expect(await web.answer(.alert(message: "three"), from: page, over: nil) == .accepted(text: nil))
        #expect(presenter.shown.map(\.message) == ["one", "three"])
    }
}

@MainActor
private final class RetainedConnectionFixture {
    let daemon = ConnectionReplacementDaemon()
    let root: URL
    let page: URL
    let host: ExtensionHostAttachment
    let controller: WebExtensionController
    let view: WKWebView
    private var nextID = 1000
    static let origin = URL(string: "https://fixture.invalid")!

    init() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        page = root.appendingPathComponent("page.html")
        try "<script>window.replyHistory=[];addEventListener('lwy-host-message',event=>replyHistory.push(event.detail));</script>"
            .write(to: page, atomically: true, encoding: .utf8)
        host = ExtensionHostAttachment(connection: ClientConnection(baseURL: Self.origin, token: "synthetic-A"),
                                       cache: ExtensionCache(root: root.appendingPathComponent("cache")),
                                       transport: daemon.transport,
                                       streamTransport: { _ in throw URLError(.notConnectedToInternet) }, now: Date.init)
        controller = WebExtensionController(origin: Self.origin, page: page, services: host.services(for: "fixture"), fileRoot: root)
        view = controller.makeWebView()
    }

    func loaded() async {
        while view.isLoading || view.url != page { await Task.yield() }
    }

    func sendHeld(_ count: Int) async throws {
        _ = try await view.callAsyncJavaScript("""
        for(let id=1;id<=count;id++)window.webkit.messageHandlers.lwyHost.postMessage({
          lwyHost:'lwy.host.v1',kind:'request',id,callKey:'old:'+id,method:'call',args:['/api/held',{}]});
        """, arguments: ["count": count], in: nil, contentWorld: .page)
        while daemon.pending.count < count { await Task.yield() }
    }

    func call() async throws -> HostReply {
        nextID += 1
        let value = try await view.callAsyncJavaScript("""
        return await new Promise(resolve=>{
          const key='current:'+id;
          const finish=reply=>{clearTimeout(timer);removeEventListener('lwy-host-message',answer);resolve(reply);};
          const answer=event=>{if(event.detail.id===id&&event.detail.callKey===key)finish(event.detail);};
          const timer=setTimeout(()=>finish({lwyHost:'lwy.host.v1',kind:'reply',id,ok:false,error:'synthetic reply timeout'}),2000);
          addEventListener('lwy-host-message',answer);
          window.webkit.messageHandlers.lwyHost.postMessage({lwyHost:'lwy.host.v1',kind:'request',id,callKey:key,
            method:'call',args:['/api/current',{}]});
        });
        """, arguments: ["id": nextID], in: nil, contentWorld: .page)
        let replyObject = try #require(value)
        return try JSONDecoder().decode(HostReply.self, from: JSONSerialization.data(withJSONObject: replyObject))
    }

    func close() {
        controller.detach(view)
        host.callOwner.close()
        while !daemon.pending.isEmpty { daemon.releaseFirst() }
        try? FileManager.default.removeItem(at: root)
    }
}

@Suite("Retained native controller recovers at the same page URL", .serialized)
@MainActor
struct RetainedConnectionControllerTests {
    @Test("Credential replacement reloads the same view and suppresses its old call", .timeLimit(.minutes(1)))
    func credentials() async throws {
        let fixture = try RetainedConnectionFixture()
        defer { fixture.close() }
        await fixture.loaded()
        #expect(try await fixture.call().ok)
        try await fixture.sendHeld(1)
        _ = try await fixture.view.evaluateJavaScript("window.beforeConnection='old'")
        let owner = fixture.host.callOwner
        fixture.host.connectionDidChange(to: ClientConnection(baseURL: RetainedConnectionFixture.origin, token: "synthetic-B"))
        fixture.controller.apply(page: fixture.page, to: fixture.view)
        await fixture.loaded()
        while fixture.daemon.cancelled < 1 { await Task.yield() }
        #expect(try await fixture.view.evaluateJavaScript("typeof window.beforeConnection") as? String == "undefined")
        let reply = try await fixture.call()
        try #require(reply.ok)
        #expect(try reply.result?.decode(as: HostCallResult.self).body == "Bearer scoped-B")
        fixture.daemon.releaseFirst()
        #expect(try await fixture.call().ok)
        #expect(try await fixture.view.evaluateJavaScript("replyHistory.some(reply=>reply.callKey==='old:1')") as? Bool == false)
        #expect(fixture.host.callOwner === owner)
        #expect(Set(fixture.daemon.mintHeaders) == Set(["Bearer synthetic-A", "Bearer synthetic-B"]))
    }

    @Test("Disconnect/reconnect cannot refill capacity held by the old same-URL controller", .timeLimit(.minutes(1)))
    func reconnectCapacity() async throws {
        let fixture = try RetainedConnectionFixture()
        defer { fixture.close() }
        await fixture.loaded()
        #expect(try await fixture.call().ok)
        try await fixture.sendHeld(64)
        let owner = fixture.host.callOwner
        fixture.host.connectionDidChange(to: nil)
        fixture.controller.apply(page: fixture.page, to: fixture.view)
        await fixture.loaded()
        fixture.host.connectionDidChange(to: ClientConnection(baseURL: RetainedConnectionFixture.origin, token: "synthetic-B"))
        fixture.controller.apply(page: fixture.page, to: fixture.view)
        await fixture.loaded()
        while fixture.daemon.cancelled < 64 { await Task.yield() }
        // sendHeld left every old continuation unresolved across both connection changes.
        let blocked = try await fixture.call()
        #expect(!blocked.ok && blocked.error == "host call unavailable")
        #expect(fixture.daemon.callHeaders.allSatisfy { $0 == "Bearer scoped-A" })
        fixture.daemon.releaseFirst()
        let recovered = try await fixture.call()
        try #require(recovered.ok)
        #expect(try recovered.result?.decode(as: HostCallResult.self).body == "Bearer scoped-B")
        #expect(fixture.host.callOwner === owner)
        #expect(try await fixture.view.evaluateJavaScript("replyHistory.some(reply=>reply.callKey?.startsWith('old:'))") as? Bool == false)
    }
}
