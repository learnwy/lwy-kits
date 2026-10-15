import Foundation
import LwyCore
import os

/// How one request authenticates to the daemon.
public enum DaemonAuth: Equatable, Sendable {
    /// The client's credential, when it has one; a revoked credential sends no header.
    case session
    /// This bearer token instead of the client's credential (a scoped token, a candidate under check).
    case bearer(String)
    /// No `Authorization` header (the public bundle files).
    case none
}

/// Why a daemon request produced no usable answer. Each case is a decision a caller can make
/// without reading a message; the underlying cause of `offline` is logged as a code only.
public enum DaemonClientError: Error, Equatable, Sendable {
    /// The path is not a relative daemon path (a scheme, a host, or a dot segment), or no URL forms.
    case invalidRequest
    /// No HTTP answer: no route, refused, timed out, or cancelled.
    case offline
    /// The daemon redirected and the request, with its token, did not follow.
    case redirectRefused
    /// Pinned TLS: the server presented another certificate than the pinned one.
    case fingerprintMismatch
    /// Pinned TLS: no certificate could be checked for the expected host and port.
    case untrustedCertificate
    /// The daemon answered 401: the credential is missing, revoked, or expired.
    case unauthorized
    /// The daemon answered another non-success status with its JSON ``ErrorBody``; branch on
    /// its ``ErrorBody/code``.
    case daemon(status: Int, ErrorBody)
    /// The daemon answered another non-success status whose body is not an ``ErrorBody``.
    case http(Int)
    /// The answer was not HTTP, or its body did not decode as the expected type.
    case invalidResponse

    /// The daemon's stable refusal class, when the daemon refused: the decoded body's code, or
    /// ``ErrorCode/unauthorized`` for a 401; `nil` for a failure the daemon did not classify.
    public var code: ErrorCode? {
        switch self {
        case .unauthorized: .unauthorized
        case let .daemon(_, body): body.code
        default: nil
        }
    }

    /// The HTTP status of a refusal, when the daemon answered one.
    public var status: Int? {
        switch self {
        case .unauthorized: 401
        case let .daemon(status, _), let .http(status): status
        default: nil
        }
    }
}

/// One daemon answer, any status: the raw form a proxy (a hosted page's call) passes on.
public struct DaemonResponse: Equatable, Sendable {
    public let status: Int
    /// Header names lowercased.
    public let headers: [String: String]
    public let body: Data

    public init(status: Int, headers: [String: String], body: Data) {
        self.status = status
        self.headers = headers
        self.body = body
    }
}

/// The daemon's bearer credential, revocable by its owner: once revoked, every client holding it
/// sends no token, so a client kept by a stale view can no longer authenticate.
public final class DaemonCredential: Sendable {
    private let state: OSAllocatedUnfairLock<String?>

    public init(_ token: String?) {
        state = OSAllocatedUnfairLock(initialState: token)
    }

    public var token: String? { state.withLock { $0 } }

    public func revoke() { state.withLock { $0 = nil } }
}

/// The one daemon HTTP client of the Apple apps and the kit.
///
/// It owns the request grammar every caller shares: a relative path on the daemon origin (no dot
/// segments), `?boundary=<id>` for a non-base boundary unless the path names one (the web
/// `useApi` rule), the bearer header, a timeout, and a transport that never follows a redirect to
/// another origin (``RedirectPolicy``) or, with a ``TLSPin``, trusts only the pinned certificate.
/// `send` returns any status; `data`, `get`, and `post` accept only 2xx and map the rest to
/// ``DaemonClientError``.
public struct DaemonClient: Sendable {
    /// One HTTP exchange. ``DaemonTransport`` makes the real ones; tests inject a fake. A thrown
    /// ``DaemonClientError`` passes through; any other error means ``DaemonClientError/offline``.
    public typealias Transport = @Sendable (URLRequest) async throws -> (Data, URLResponse)

    /// One streaming HTTP exchange: the answer's head, then its body as it arrives, in chunks
    /// split anywhere. Ending the stream's iteration cancels the exchange. ``DaemonTransport``
    /// makes the real ones; tests inject a fake. Errors pass as for ``Transport``.
    public typealias StreamTransport = @Sendable (URLRequest) async throws
        -> (URLResponse, AsyncThrowingStream<Data, any Error>)

    /// Seconds a request may wait for the daemon before it counts as offline.
    public static let defaultTimeout: TimeInterval = 15

    static let log = LwyLog(subsystem: "learnwy.lwy-apple").logger("daemon-client")

    public let baseURL: URL
    public let boundary: String
    public let credential: DaemonCredential?
    public let timeout: TimeInterval
    private let transport: Transport
    let streamTransport: StreamTransport

    /// - Parameters:
    ///   - baseURL: The daemon origin; request paths resolve under its path.
    ///   - boundary: Appended as `?boundary=<id>` unless it is `base` or the path names one.
    ///   - credential: The bearer token of ``DaemonAuth/session`` requests.
    ///   - timeout: Per-request timeout.
    ///   - pin: When set (and no transport is injected), only this certificate is trusted.
    ///   - redirects: Which redirects the transport may follow; never another origin.
    ///   - transport: Replaces the URLSession transport (tests).
    ///   - streamTransport: Replaces the URLSession transport of ``events(_:auth:headers:)`` (tests).
    public init(baseURL: URL, boundary: String = "base", credential: DaemonCredential? = nil,
                timeout: TimeInterval = defaultTimeout, pin: TLSPin? = nil,
                redirects: RedirectPolicy = .sameOrigin, transport: Transport? = nil,
                streamTransport: StreamTransport? = nil) {
        self.baseURL = baseURL
        self.boundary = boundary
        self.credential = credential
        self.timeout = timeout
        if let transport {
            self.transport = transport
        } else if let pin {
            self.transport = DaemonTransport.pinned(pin, redirects: redirects)
        } else {
            self.transport = DaemonTransport.standard(redirects: redirects)
        }
        if let streamTransport {
            self.streamTransport = streamTransport
        } else if let pin {
            self.streamTransport = DaemonTransport.pinnedStream(pin, redirects: redirects)
        } else {
            self.streamTransport = DaemonTransport.standardStream(redirects: redirects)
        }
    }

    /// `path` on the daemon origin, with the boundary query. A scheme, a host, or a `.`/`..`
    /// segment (also percent-encoded) is refused: a caller's path never reaches another origin or
    /// climbs out of the route it names.
    public func url(for path: String) throws -> URL {
        guard let relative = URLComponents(string: path),
              relative.scheme == nil, relative.host == nil,
              var components = URLComponents(url: baseURL, resolvingAgainstBaseURL: false) else { throw DaemonClientError.invalidRequest }
        let segments = relative.percentEncodedPath.split(separator: "/")
        guard !segments.contains(where: { [".", ".."].contains($0.removingPercentEncoding ?? String($0)) }) else {
            throw DaemonClientError.invalidRequest
        }
        let basePath = components.percentEncodedPath.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        let requestPath = relative.percentEncodedPath.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        components.percentEncodedPath = "/" + [basePath, requestPath].filter { !$0.isEmpty }.joined(separator: "/")
        // The caller's query is kept byte for byte; only the boundary item may be added.
        var query = relative.percentEncodedQuery
        let named = relative.queryItems?.contains { $0.name == "boundary" } ?? false
        if boundary != "base", !named {
            let item = "boundary=" + (boundary.addingPercentEncoding(withAllowedCharacters: Self.queryValue) ?? "")
            query = query.map { $0.isEmpty ? item : $0 + "&" + item } ?? item
        }
        components.percentEncodedQuery = query
        components.percentEncodedFragment = relative.percentEncodedFragment
        guard let url = components.url else { throw DaemonClientError.invalidRequest }
        return url
    }

    private static let queryValue = CharacterSet.alphanumerics.union(CharacterSet(charactersIn: "-._~"))

    /// The request for `path`. A caller's `Authorization` header is dropped: only `auth` sets it.
    public func request(_ method: String = "GET", _ path: String, auth: DaemonAuth = .session,
                        headers: [String: String] = [:], body: Data? = nil) throws -> URLRequest {
        var request = try URLRequest(url: url(for: path), cachePolicy: .reloadIgnoringLocalCacheData,
                                     timeoutInterval: timeout)
        request.httpMethod = method
        for (name, value) in headers where name.caseInsensitiveCompare("Authorization") != .orderedSame {
            request.setValue(value, forHTTPHeaderField: name)
        }
        if let token = bearer(auth) { request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization") }
        request.httpBody = body
        return request
    }

    private func bearer(_ auth: DaemonAuth) -> String? {
        switch auth {
        case .session: credential?.token
        case let .bearer(token): token
        case .none: nil
        }
    }

    /// Sends a prepared request; any HTTP status is an answer.
    public func send(_ request: URLRequest) async throws -> DaemonResponse {
        let data: Data
        let response: URLResponse
        do {
            (data, response) = try await transport(request)
        } catch let error as DaemonClientError {
            Self.log.error("daemon request refused: \(String(describing: error), privacy: .public)")
            throw error
        } catch {
            Self.log.error("daemon request failed: \(LwyLog.code(of: error), privacy: .public)")
            throw DaemonClientError.offline
        }
        guard let http = response as? HTTPURLResponse else { throw DaemonClientError.invalidResponse }
        var headers: [String: String] = [:]
        for (name, value) in http.allHeaderFields {
            if let name = name as? String, let value = value as? String { headers[name.lowercased()] = value }
        }
        return DaemonResponse(status: http.statusCode, headers: headers, body: data)
    }

    /// Sends `method path`; any HTTP status is an answer.
    public func send(_ method: String = "GET", _ path: String, auth: DaemonAuth = .session,
                     headers: [String: String] = [:], body: Data? = nil) async throws -> DaemonResponse {
        try await send(request(method, path, auth: auth, headers: headers, body: body))
    }

    /// The body of a 2xx answer; any other status throws its ``DaemonClientError``.
    public func data(_ method: String = "GET", _ path: String, auth: DaemonAuth = .session,
                     headers: [String: String] = [:], body: Data? = nil) async throws -> Data {
        let response = try await send(method, path, auth: auth, headers: headers, body: body)
        try Self.check(response)
        return response.body
    }

    /// A 2xx JSON answer decoded as `T`.
    public func get<T: Decodable>(_ path: String, auth: DaemonAuth = .session, as _: T.Type = T.self) async throws -> T {
        try await decode(data("GET", path, auth: auth))
    }

    /// Posts `body` as JSON and decodes the 2xx JSON answer as `T`.
    public func post<T: Decodable>(_ path: String, json body: some Encodable, auth: DaemonAuth = .session,
                                   as _: T.Type = T.self) async throws -> T {
        let encoded = try JSONEncoder().encode(body)
        return try await decode(data("POST", path, auth: auth, headers: ["Content-Type": "application/json"], body: encoded))
    }

    /// Maps an answer that is not success to its error: the status's, or
    /// ``DaemonClientError/daemon(status:_:)`` when the body is the daemon's ``ErrorBody``.
    public static func check(_ response: DaemonResponse) throws {
        do {
            try check(status: response.status)
        } catch let DaemonClientError.http(status) {
            guard let body = try? JSONDecoder().decode(ErrorBody.self, from: response.body) else {
                throw DaemonClientError.http(status)
            }
            log.notice("daemon refused: \(body.code.rawValue, privacy: .public)")
            throw DaemonClientError.daemon(status: status, body)
        }
    }

    /// Maps a status that is not success to its error, without a body.
    public static func check(status: Int) throws {
        switch status {
        case 200 ..< 300: return
        // The transport follows same-origin redirects itself, so one still here was refused.
        case 300 ..< 400: throw DaemonClientError.redirectRefused
        case 401: throw DaemonClientError.unauthorized
        default:
            log.notice("daemon answered \(status, privacy: .public)")
            throw DaemonClientError.http(status)
        }
    }

    private func decode<T: Decodable>(_ data: Data) throws -> T {
        do {
            return try JSONDecoder().decode(T.self, from: data)
        } catch {
            Self.log.error("daemon answer did not decode: \(LwyLog.code(of: error), privacy: .public)")
            throw DaemonClientError.invalidResponse
        }
    }
}
