import CryptoKit
import Foundation
import Security

/// The SHA-256 of the one certificate a pinned connection trusts.
public struct TLSPin: Equatable, Sendable {
    /// 64 lowercase hex digits.
    public let sha256: String

    /// Accepts 64 hex digits or 32 colon-separated hex pairs, in either case.
    public init?(fingerprint value: String) {
        let compact: String
        if value.contains(":") {
            let pairs = value.split(separator: ":", omittingEmptySubsequences: false)
            guard pairs.count == 32, pairs.allSatisfy({ Self.isHex($0, count: 2) }) else { return nil }
            compact = pairs.joined()
        } else {
            compact = value
        }
        guard Self.isHex(Substring(compact), count: 64) else { return nil }
        sha256 = compact.lowercased()
    }

    private static func isHex(_ value: Substring, count: Int) -> Bool {
        value.utf8.count == count && value.utf8.allSatisfy {
            (48 ... 57).contains($0) || (65 ... 70).contains($0) || (97 ... 102).contains($0)
        }
    }
}

/// One ephemeral HTTPS exchange with the certificate pin enforced during TLS negotiation.
enum PinnedTransport {
    /// The delegate that enforces `pin` for `request`'s host and port; a request that is not
    /// plain HTTPS to a valid port is refused before any connection.
    private static func delegate(for request: URLRequest, pin: TLSPin,
                                 redirects: RedirectPolicy) throws -> PinnedServerTrustDelegate {
        guard let url = request.url, url.scheme == "https",
              url.user == nil, url.password == nil,
              let host = url.host, !host.isEmpty,
              (1 ... 65535).contains(url.port ?? 443) else { throw DaemonClientError.invalidRequest }
        return PinnedServerTrustDelegate(expected: TLSPeer(host: host, port: url.port ?? 443), pin: pin,
                                         redirects: redirects)
    }

    /// One pinned streaming exchange: the session lives until the body stream ends.
    static func stream(_ request: URLRequest, pin: TLSPin,
                       redirects: RedirectPolicy) async throws -> (URLResponse, AsyncThrowingStream<Data, any Error>) {
        let delegate = try delegate(for: request, pin: pin, redirects: redirects)
        let session = URLSession(configuration: DaemonTransport.streamConfiguration(),
                                 delegate: delegate, delegateQueue: nil)
        do {
            let (bytes, response) = try await session.bytes(for: request)
            guard delegate.didVerifyCertificate else {
                throw delegate.failure ?? DaemonClientError.untrustedCertificate
            }
            return (response, DaemonTransport.chunks(of: bytes, onEnd: { session.invalidateAndCancel() }))
        } catch {
            session.invalidateAndCancel()
            if let failure = delegate.failure { throw failure }
            throw error
        }
    }

    static func send(_ request: URLRequest, pin: TLSPin,
                     redirects: RedirectPolicy) async throws -> (Data, URLResponse) {
        let delegate = try delegate(for: request, pin: pin, redirects: redirects)
        let session = URLSession(configuration: DaemonTransport.ephemeralConfiguration(),
                                 delegate: delegate, delegateQueue: nil)
        defer { session.finishTasksAndInvalidate() }
        do {
            let (data, response) = try await session.data(for: request)
            guard delegate.didVerifyCertificate else {
                throw delegate.failure ?? DaemonClientError.untrustedCertificate
            }
            return (data, response)
        } catch {
            if let failure = delegate.failure { throw failure }
            throw error
        }
    }
}

/// The host and port of a TLS peer.
struct TLSPeer: Equatable {
    let host: String
    let port: Int

    func matches(_ other: TLSPeer) -> Bool {
        host.caseInsensitiveCompare(other.host) == .orderedSame && port == other.port
    }
}

/// A single-request delegate; no challenge falls back to the system or another credential source.
final class PinnedServerTrustDelegate: NSObject, URLSessionDelegate, URLSessionTaskDelegate, @unchecked Sendable {
    private let expected: TLSPeer
    private let pin: TLSPin
    private let redirects: RedirectPolicy
    private let lock = NSLock()
    private var verified = false
    private var rejection: DaemonClientError?

    init(expected: TLSPeer, pin: TLSPin, redirects: RedirectPolicy) {
        self.expected = expected
        self.pin = pin
        self.redirects = redirects
    }

    var didVerifyCertificate: Bool { lock.withLock { verified } }
    var failure: DaemonClientError? { lock.withLock { rejection } }

    func urlSession(
        _: URLSession,
        didReceive challenge: URLAuthenticationChallenge,
        completionHandler: @escaping @Sendable (URLSession.AuthChallengeDisposition, URLCredential?) -> Void
    ) {
        let space = challenge.protectionSpace
        guard space.authenticationMethod == NSURLAuthenticationMethodServerTrust,
              let trust = space.serverTrust else {
            reject(.untrustedCertificate, completionHandler: completionHandler)
            return
        }
        if let rejection = Self.rejection(expected: expected, observed: TLSPeer(host: space.host, port: space.port),
                                          pin: pin, trust: trust) {
            reject(rejection, completionHandler: completionHandler)
            return
        }
        // The pin authenticates this exact certificate, including its public key. The daemon's
        // self-signed certificate uses rcgen's long validity and has no serverAuth EKU, so
        // platform CA/SSL policy evaluation cannot be the trust decision for this LAN link.
        // URLSession still completes the TLS handshake before it sends any HTTP bytes.
        lock.withLock { verified = true }
        completionHandler(.useCredential, URLCredential(trust: trust))
    }

    func urlSession(
        _: URLSession,
        task: URLSessionTask,
        willPerformHTTPRedirection _: HTTPURLResponse,
        newRequest request: URLRequest,
        completionHandler: @escaping @Sendable (URLRequest?) -> Void
    ) {
        guard let original = task.originalRequest?.url,
              let destination = request.url,
              redirects.allows(from: original, to: destination) else {
            lock.withLock { rejection = .redirectRefused }
            completionHandler(nil)
            return
        }
        completionHandler(request)
    }

    /// Reads the TLS peer leaf, then applies the same comparison used by the challenge handler.
    static func rejection(expected: TLSPeer, observed: TLSPeer, pin: TLSPin, trust: SecTrust) -> DaemonClientError? {
        guard let chain = SecTrustCopyCertificateChain(trust) as? [SecCertificate],
              let leaf = chain.first else { return .untrustedCertificate }
        return rejection(expected: expected, observed: observed, pin: pin,
                         certificateDER: SecCertificateCopyData(leaf) as Data)
    }

    /// Compares the leaf certificate fingerprint before any HTTP request is authorized.
    static func rejection(expected: TLSPeer, observed: TLSPeer, pin: TLSPin,
                          certificateDER: Data) -> DaemonClientError? {
        guard observed.matches(expected) else { return .untrustedCertificate }
        let actual = SHA256.hash(data: certificateDER).map { String(format: "%02x", $0) }.joined()
        return actual == pin.sha256 ? nil : .fingerprintMismatch
    }

    private func reject(
        _ error: DaemonClientError,
        completionHandler: @escaping @Sendable (URLSession.AuthChallengeDisposition, URLCredential?) -> Void
    ) {
        lock.withLock { rejection = error }
        completionHandler(.cancelAuthenticationChallenge, nil)
    }
}
