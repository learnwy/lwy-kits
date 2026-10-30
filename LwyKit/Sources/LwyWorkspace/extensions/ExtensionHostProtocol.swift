import Foundation
import LwyCore
import LwyDaemon
import LwyUI

// The wire values of `lwy.host.v1` (`HostMethod`, `HostCallInit`, `HostCallResult`,
// `HostPresentation`, `HostReply`, `HostEventMessage`, `JSONValue`) are generated from the Rust
// contract into `HostWire.generated.swift`; the names below keep the earlier spelling compiling.

/// The closed set of host methods a page may request; the generated ``HostMethod``.
public typealias ExtensionHostMethod = HostMethod
/// A daemon call a page asked its host to make; the generated ``HostCallInit``.
public typealias ExtensionHostCallInit = HostCallInit
/// The daemon's answer to a page's call; the generated ``HostCallResult``.
public typealias ExtensionHostCallResult = HostCallResult

public extension HostCallInit {
    /// The HTTP method the call uses: the page's, else `GET`.
    var effectiveMethod: String { method ?? "GET" }
}

public extension JSONValue {
    /// `value` as a JSON value, through its `Encodable` form.
    init(encoding value: some Encodable) throws {
        self = try JSONDecoder().decode(JSONValue.self, from: JSONEncoder().encode(value))
    }

    /// This value decoded as `T`, through its JSON form.
    func decode<T: Decodable>(as _: T.Type = T.self) throws -> T {
        try JSONDecoder().decode(T.self, from: JSONEncoder().encode(self))
    }
}

public enum ExtensionHostError: Error, Equatable {
    case invalidArgument(String)
    case unknownMethod
    case refused(String)
    case transport(String)
}

/// What a shell offers a hosted page. Store values are JSON values; `nil` is an absent key.
@MainActor
public protocol ExtensionHostServices: AnyObject {
    /// Stable owner supplied by an attachment; nil for a standalone controller.
    var callOwner: ExtensionHostCallOwner? { get }
    func presentation() -> HostPresentation
    func call(path: String, init: HostCallInit) async throws -> HostCallResult
    func storeGet(key: String) async throws -> JSONValue?
    func storeSet(key: String, value: JSONValue) async throws
    func storeDelete(key: String) async throws
    func notify(title: String, body: String?) async throws
    func open(url: String) async throws
    /// Put `content` on the system clipboard; the dispatcher has checked it (``HostContent/checked()``).
    func clipboardWrite(content: HostContent) async throws
    /// Save `content` as a file the person names, starting from `name` (already a plain file name).
    func download(name: String, content: HostContent) async throws -> HostDownloadOutcome
    /// The daemon's events for the page's extension, until the page stops listening; the host
    /// forwards each to the page as a host event.
    func events() -> AsyncStream<ExtensionEvent>
}

public extension ExtensionHostServices {
    var callOwner: ExtensionHostCallOwner? { nil }
    /// No events: a host without a daemon event stream.
    func events() -> AsyncStream<ExtensionEvent> { AsyncStream { $0.finish() } }
}

/// The wire of `lwy.host.v1` over a WebKit message handler: a request is a ``HostRequest``, a
/// reply a ``HostReply``, an event a ``HostEventMessage``.
public enum ExtensionHostProtocol {
    /// The protocol identifier, ``HostWire/hostProtocol``.
    public static let version = HostWire.hostProtocol

    /// One v1 request as received from a page: a ``HostRequest`` whose method is not yet known
    /// to be a ``HostMethod``, so an unknown one can still be answered.
    public struct Request: Decodable, Equatable, Sendable {
        public let lwyHost: String
        public let kind: HostMessageKind
        public let id: UInt64
        public let callKey: String?
        public let method: String
        public let args: [JSONValue]
    }

    /// The parts of a v1 request, or `nil` when `message` (a WebKit message body) is not one.
    public static func request(from message: Any) -> Request? {
        guard JSONSerialization.isValidJSONObject(message),
              let data = try? JSONSerialization.data(withJSONObject: message) else { return nil }
        return request(from: data)
    }

    /// The parts of a v1 request in its JSON form, or `nil` when it is not one.
    public static func request(from data: Data) -> Request? {
        guard let request = try? JSONDecoder().decode(Request.self, from: data),
              request.lwyHost == version, request.kind == .request,
              valid(id: request.id, callKey: request.callKey),
              request.callKey == nil || request.method == "call" else { return nil }
        return request
    }

    public static func reply(id: UInt64, result: JSONValue?, callKey: String? = nil) -> HostReply {
        HostReply(lwyHost: version, kind: .reply, id: id, ok: true, callKey: callKey, result: result)
    }

    public static func failure(id: UInt64, error: String, callKey: String? = nil) -> HostReply {
        HostReply(lwyHost: version, kind: .reply, id: id, ok: false, callKey: callKey, error: error)
    }

    static func valid(id: UInt64, callKey: String?) -> Bool {
        guard id > 0, id <= 9_007_199_254_740_991 else { return false }
        guard let callKey else { return true }
        return !callKey.isEmpty && callKey.utf8.count <= 80 && callKey.utf8.allSatisfy { $0 >= 33 && $0 <= 126 }
    }

    public static func event(type: String, data: JSONValue?) -> HostEventMessage {
        HostEventMessage(lwyHost: version, kind: .event, event: HostEvent(type: type, data: data))
    }

    /// The host event that carries a daemon event to a page: its type, with the event as data.
    public static func event(_ event: ExtensionEvent) throws -> HostEventMessage {
        try self.event(type: event.type.rawValue, data: JSONValue(encoding: event))
    }

    /// Answer one message: the reply for a request (an error reply for an unknown or malformed
    /// one), `nil` for anything that is not a request.
    @MainActor
    public static func dispatch(_ message: Any, services: ExtensionHostServices) async -> HostReply? {
        guard let request = request(from: message) else { return nil }
        return await answer(request, services: services)
    }

    /// Answer one request.
    @MainActor
    public static func answer(_ request: Request, services: ExtensionHostServices) async -> HostReply {
        guard let method = HostMethod(rawValue: request.method) else {
            return failure(id: request.id, error: describe(.unknownMethod), callKey: request.callKey)
        }
        do {
            return try await reply(id: request.id, result: perform(method, args: request.args, services: services), callKey: request.callKey)
        } catch let error as ExtensionHostError {
            return failure(id: request.id, error: describe(error), callKey: request.callKey)
        } catch {
            // Any other error's own text can carry paths, URLs, or server wording: the page gets
            // a fixed phrase and the diagnostic code only.
            let code = UserFacingError(error).code ?? LwyLog.code(of: error)
            return failure(id: request.id, error: "the host could not complete the request (\(code))", callKey: request.callKey)
        }
    }

    private static func describe(_ error: ExtensionHostError) -> String {
        switch error {
        case let .invalidArgument(what): "\(what) must be a string"
        case .unknownMethod: "unknown host method"
        case let .refused(why): why
        case let .transport(why): why
        }
    }

    private static func string(_ args: [JSONValue], _ index: Int, _ what: String) throws -> String {
        guard index < args.count, case let .string(value) = args[index] else {
            throw ExtensionHostError.invalidArgument(what)
        }
        return value
    }

    /// The argument at `index`, `nil` when absent or `null`.
    private static func optional(_ args: [JSONValue], _ index: Int) -> JSONValue? {
        guard index < args.count, args[index] != .null else { return nil }
        return args[index]
    }

    @MainActor
    private static func perform(_ method: HostMethod, args: [JSONValue],
                                services: ExtensionHostServices) async throws -> JSONValue? {
        switch method {
        case .presentation:
            return try JSONValue(encoding: services.presentation())
        case .call:
            let path = try string(args, 0, "path")
            let callInit: HostCallInit
            do {
                callInit = try optional(args, 1)?.decode() ?? HostCallInit()
            } catch {
                throw ExtensionHostError.refused("call options must be { method, headers, body } strings")
            }
            return try await JSONValue(encoding: services.call(path: path, init: callInit))
        case .storeGet:
            return try await services.storeGet(key: string(args, 0, "key"))
        case .storeSet:
            try await services.storeSet(key: string(args, 0, "key"), value: args.count > 1 ? args[1] : .null)
            return nil
        case .storeDelete:
            try await services.storeDelete(key: string(args, 0, "key"))
            return nil
        case .notify:
            let body: String? = if optional(args, 1) != nil { try string(args, 1, "body") } else { nil }
            try await services.notify(title: string(args, 0, "title"), body: body)
            return nil
        case .open:
            try await services.open(url: string(args, 0, "url"))
            return nil
        case .clipboardWrite, .download:
            return try await performEffect(method, args: args, services: services)
        }
    }

    /// The system effects: the clipboard and a download, each with checked content.
    @MainActor
    private static func performEffect(_ method: HostMethod, args: [JSONValue],
                                      services: ExtensionHostServices) async throws -> JSONValue? {
        if method == .clipboardWrite {
            try await services.clipboardWrite(content: content(args, 0))
            return nil
        }
        let name = try HostContent.checkedFileName(string(args, 0, "name"))
        return try await JSONValue(encoding: services.download(name: name, content: content(args, 1)))
    }

    /// The checked ``HostContent`` at `index`.
    private static func content(_ args: [JSONValue], _ index: Int) throws -> HostContent {
        guard let value = optional(args, index), let decoded: HostContent = try? value.decode() else {
            throw ExtensionHostError.refused("content must be an object")
        }
        return try decoded.checked()
    }
}
