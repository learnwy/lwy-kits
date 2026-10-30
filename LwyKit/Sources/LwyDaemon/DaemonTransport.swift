import Foundation

/// Which redirects a daemon request may follow. A redirect to another origin is never followed:
/// the request carries the daemon token, which must not reach anyone else.
public enum RedirectPolicy: Sendable {
    /// Follow a redirect only to the same scheme, host, and port.
    case sameOrigin
    /// Follow none (a request whose single answer is the contract, such as pairing).
    case refuseAll

    /// Whether a redirect from `original` to `destination` may be followed.
    public func allows(from original: URL, to destination: URL) -> Bool {
        guard self == .sameOrigin else { return false }
        return original.scheme?.lowercased() == destination.scheme?.lowercased()
            && original.host?.lowercased() == destination.host?.lowercased()
            && Self.port(original) == Self.port(destination)
    }

    private static func port(_ url: URL) -> Int? {
        url.port ?? (url.scheme?.lowercased() == "https" ? 443 : 80)
    }
}

/// The transports a ``DaemonClient`` sends through.
public enum DaemonTransport {
    /// URLSession without cookies, credential storage, or a cache, under `redirects`. The two
    /// sessions are shared, so connections to the daemon are reused across requests. An injected
    /// configuration owns a separate session (for isolated protocol adapters and tests).
    public static func standard(redirects: RedirectPolicy = .sameOrigin,
                                configuration: URLSessionConfiguration? = nil) -> DaemonClient.Transport {
        if let configuration {
            let owner = ConfiguredDaemonSession(makeSession(redirects, configuration: configuration))
            return { request in try await owner.session.data(for: request) }
        }
        let session = redirects == .sameOrigin ? sameOriginSession : refuseAllSession
        return { request in try await session.data(for: request) }
    }

    /// One pinned HTTPS exchange per request: TLS trusts only the certificate whose SHA-256 is
    /// `pin`, checked before any HTTP byte is sent.
    public static func pinned(_ pin: TLSPin, redirects: RedirectPolicy = .sameOrigin) -> DaemonClient.Transport {
        { request in try await PinnedTransport.send(request, pin: pin, redirects: redirects) }
    }

    /// Streaming exchanges (server-sent events) under `redirects`, on sessions whose timeouts
    /// suit a long-lived answer: silence longer than ``DaemonClient/streamIdleTimeout`` drops it.
    public static func standardStream(redirects: RedirectPolicy = .sameOrigin) -> DaemonClient.StreamTransport {
        let session = redirects == .sameOrigin ? sameOriginStreamSession : refuseAllStreamSession
        return { request in
            let (bytes, response) = try await session.bytes(for: request)
            return (response, chunks(of: bytes, onEnd: {}))
        }
    }

    /// One pinned streaming exchange per request; its session ends with the stream.
    public static func pinnedStream(_ pin: TLSPin, redirects: RedirectPolicy = .sameOrigin) -> DaemonClient.StreamTransport {
        { request in try await PinnedTransport.stream(request, pin: pin, redirects: redirects) }
    }

    /// `bytes` as line-sized chunks. The reading task belongs to the stream: it is cancelled
    /// (and with it the URLSession task) when the consumer stops, and `onEnd` runs either way.
    static func chunks(of bytes: URLSession.AsyncBytes,
                       onEnd: @escaping @Sendable () -> Void) -> AsyncThrowingStream<Data, any Error> {
        let (stream, continuation) = AsyncThrowingStream<Data, any Error>.makeStream()
        let task = Task {
            var chunk = Data()
            do {
                for try await byte in bytes {
                    chunk.append(byte)
                    // A line is the unit an event stream completes on; flush at each one.
                    if byte == 0x0A {
                        continuation.yield(chunk)
                        chunk.removeAll(keepingCapacity: true)
                    }
                }
                if !chunk.isEmpty { continuation.yield(chunk) }
                continuation.finish()
            } catch {
                continuation.finish(throwing: error)
            }
            onEnd()
        }
        continuation.onTermination = { _ in task.cancel() }
        return stream
    }

    private static let sameOriginSession = makeSession(.sameOrigin)
    private static let refuseAllSession = makeSession(.refuseAll)
    private static let sameOriginStreamSession = makeSession(.sameOrigin, configuration: streamConfiguration())
    private static let refuseAllStreamSession = makeSession(.refuseAll, configuration: streamConfiguration())

    private static func makeSession(_ policy: RedirectPolicy,
                                    configuration: URLSessionConfiguration = ephemeralConfiguration()) -> URLSession {
        URLSession(configuration: configuration, delegate: RedirectGuard(policy: policy), delegateQueue: nil)
    }

    /// ``ephemeralConfiguration()`` for a long-lived answer: the idle limit is the stream's, and
    /// the whole answer may last a day before the session ends it (the caller reconnects).
    static func streamConfiguration() -> URLSessionConfiguration {
        let configuration = ephemeralConfiguration()
        configuration.timeoutIntervalForRequest = DaemonClient.streamIdleTimeout
        configuration.timeoutIntervalForResource = 24 * 60 * 60
        return configuration
    }

    static func ephemeralConfiguration() -> URLSessionConfiguration {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.httpShouldSetCookies = false
        configuration.httpCookieStorage = nil
        configuration.urlCredentialStorage = nil
        configuration.urlCache = nil
        configuration.requestCachePolicy = .reloadIgnoringLocalCacheData
        configuration.timeoutIntervalForRequest = DaemonClient.defaultTimeout
        configuration.timeoutIntervalForResource = DaemonClient.defaultTimeout * 2
        return configuration
    }
}

/// Answers a redirect by its policy; a refused one ends the task with the redirect response,
/// which ``DaemonClient/check(status:)`` reports as ``DaemonClientError/redirectRefused``.
final class RedirectGuard: NSObject, URLSessionTaskDelegate, Sendable {
    let policy: RedirectPolicy

    init(policy: RedirectPolicy) {
        self.policy = policy
    }

    func urlSession(_: URLSession, task: URLSessionTask, willPerformHTTPRedirection _: HTTPURLResponse,
                    newRequest request: URLRequest,
                    completionHandler: @escaping @Sendable (URLRequest?) -> Void) {
        guard let original = task.originalRequest?.url, let destination = request.url,
              policy.allows(from: original, to: destination) else {
            DaemonClient.log.notice("daemon redirect refused")
            completionHandler(nil)
            return
        }
        completionHandler(request)
    }
}

/// The injected transport owns its session until its last executing closure releases it.
private final class ConfiguredDaemonSession: Sendable {
    let session: URLSession
    init(_ session: URLSession) { self.session = session }
    deinit { session.invalidateAndCancel() }
}
