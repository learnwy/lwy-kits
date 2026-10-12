import Foundation

/// The closed set of host methods a page may request (`lwy.host.v1`, the same list as
/// `@lwy/host`). A request naming anything else is answered with an error, never dispatched.
public enum ExtensionHostMethod: String, CaseIterable, Sendable {
    case presentation
    case call
    case storeGet = "store.get"
    case storeSet = "store.set"
    case storeDelete = "store.delete"
    case notify
    case open
}

/// A daemon call a page asked its host to make on its behalf.
public struct ExtensionHostCallInit: Equatable, Sendable {
    public var method: String
    public var headers: [String: String]
    public var body: String?

    public init(method: String = "GET", headers: [String: String] = [:], body: String? = nil) {
        self.method = method
        self.headers = headers
        self.body = body
    }

    /// From the page's `{ method, headers, body }` object; anything else is the default call.
    public init(json: Any?) {
        let object = json as? [String: Any] ?? [:]
        self.init(method: object["method"] as? String ?? "GET",
                  headers: (object["headers"] as? [String: String]) ?? [:],
                  body: object["body"] as? String)
    }
}

/// The daemon's answer, flattened so it crosses the message channel.
public struct ExtensionHostCallResult: Equatable, Sendable {
    public let status: Int
    public let headers: [String: String]
    public let body: String

    public init(status: Int, headers: [String: String], body: String) {
        self.status = status
        self.headers = headers
        self.body = body
    }

    var json: [String: Any] { ["status": status, "headers": headers, "body": body] }
}

public enum ExtensionHostError: Error, Equatable {
    case invalidArgument(String)
    case unknownMethod
    case refused(String)
    case transport(String)
}

/// What a shell offers a hosted page. Store values are JSON values (`JSONSerialization`).
@MainActor
public protocol ExtensionHostServices: AnyObject {
    func presentation() -> [String: String]
    func call(path: String, init: ExtensionHostCallInit) async throws -> ExtensionHostCallResult
    func storeGet(key: String) async throws -> Any?
    func storeSet(key: String, value: Any?) async throws
    func storeDelete(key: String) async throws
    func notify(title: String, body: String?) async throws
    func open(url: String) async throws
}

/// The wire of `lwy.host.v1` over a WebKit message handler: a request is a JSON object
/// `{ lwyHost, kind: "request", id, method, args }`, a reply `{ lwyHost, kind: "reply", id, ok,
/// result | error }`, an event `{ lwyHost, kind: "event", event }`.
public enum ExtensionHostProtocol {
    public static let version = "lwy.host.v1"

    /// One v1 request as received from a page.
    public struct Request {
        public let id: Int
        public let method: String
        public let args: [Any]
    }

    /// The parts of a v1 request, or `nil` when `message` is not one.
    public static func request(from message: Any) -> Request? {
        guard let object = message as? [String: Any],
              object["lwyHost"] as? String == version,
              object["kind"] as? String == "request",
              let id = object["id"] as? Int,
              let method = object["method"] as? String,
              let args = object["args"] as? [Any] else { return nil }
        return Request(id: id, method: method, args: args)
    }

    public static func reply(id: Int, result: Any?) -> [String: Any] {
        var out: [String: Any] = ["lwyHost": version, "kind": "reply", "id": id, "ok": true]
        if let result { out["result"] = result }
        return out
    }

    public static func failure(id: Int, error: String) -> [String: Any] {
        ["lwyHost": version, "kind": "reply", "id": id, "ok": false, "error": error]
    }

    public static func event(type: String, data: Any?) -> [String: Any] {
        var event: [String: Any] = ["type": type]
        if let data { event["data"] = data }
        return ["lwyHost": version, "kind": "event", "event": event]
    }

    /// Answer one message: the reply for a request (an error reply for an unknown or malformed
    /// one), `nil` for anything that is not a request.
    @MainActor
    public static func dispatch(_ message: Any, services: ExtensionHostServices) async -> [String: Any]? {
        guard let request = request(from: message) else { return nil }
        guard let method = ExtensionHostMethod(rawValue: request.method) else {
            return failure(id: request.id, error: "unknown host method")
        }
        do {
            return try await reply(id: request.id, result: perform(method, args: request.args, services: services))
        } catch let error as ExtensionHostError {
            return failure(id: request.id, error: describe(error))
        } catch {
            return failure(id: request.id, error: error.localizedDescription)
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

    private static func string(_ args: [Any], _ index: Int, _ what: String) throws -> String {
        guard index < args.count, let value = args[index] as? String else {
            throw ExtensionHostError.invalidArgument(what)
        }
        return value
    }

    @MainActor
    private static func perform(_ method: ExtensionHostMethod, args: [Any],
                                services: ExtensionHostServices) async throws -> Any? {
        switch method {
        case .presentation:
            return services.presentation()
        case .call:
            let path = try string(args, 0, "path")
            return try await services.call(path: path, init: ExtensionHostCallInit(json: args.count > 1 ? args[1] : nil)).json
        case .storeGet:
            return try await services.storeGet(key: string(args, 0, "key"))
        case .storeSet:
            try await services.storeSet(key: string(args, 0, "key"), value: args.count > 1 ? args[1] : nil)
            return nil
        case .storeDelete:
            try await services.storeDelete(key: string(args, 0, "key"))
            return nil
        case .notify:
            let body: String? = if args.count > 1, !(args[1] is NSNull) { try string(args, 1, "body") } else { nil }
            try await services.notify(title: string(args, 0, "title"), body: body)
            return nil
        case .open:
            try await services.open(url: string(args, 0, "url"))
            return nil
        }
    }
}
