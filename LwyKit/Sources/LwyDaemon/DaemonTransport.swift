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
    /// sessions are shared, so connections to the daemon are reused across requests.
    public static func standard(redirects: RedirectPolicy = .sameOrigin) -> DaemonClient.Transport {
        let session = redirects == .sameOrigin ? sameOriginSession : refuseAllSession
        return { request in try await session.data(for: request) }
    }

    /// One pinned HTTPS exchange per request: TLS trusts only the certificate whose SHA-256 is
    /// `pin`, checked before any HTTP byte is sent.
    public static func pinned(_ pin: TLSPin, redirects: RedirectPolicy = .sameOrigin) -> DaemonClient.Transport {
        { request in try await PinnedTransport.send(request, pin: pin, redirects: redirects) }
    }

    private static let sameOriginSession = makeSession(.sameOrigin)
    private static let refuseAllSession = makeSession(.refuseAll)

    private static func makeSession(_ policy: RedirectPolicy) -> URLSession {
        URLSession(configuration: ephemeralConfiguration(), delegate: RedirectGuard(policy: policy), delegateQueue: nil)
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
