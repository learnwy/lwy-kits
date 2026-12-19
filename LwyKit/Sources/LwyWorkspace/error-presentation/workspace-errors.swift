import LwyDaemon
import LwyI18n
import LwyUI

/// A daemon request that produced no usable answer reads as "request failed" with the reason:
/// the daemon's refusal class (its `ErrorCode`, the same wording the web app shows) or what
/// went wrong before an answer arrived.
extension DaemonClientError: UserFacingErrorConvertible {
    public var userFacingError: UserFacingError {
        UserFacingError(title: L.key(.errorRequestFailed), message: L.key(messageKey), code: diagnosticCode)
    }

    var messageKey: LwyKitStringKey {
        switch self {
        case .invalidRequest: .errorInvalidRequest
        case .offline: .errorOffline
        case .redirectRefused: .errorRedirectRefused
        case .fingerprintMismatch: .errorFingerprintMismatch
        case .untrustedCertificate: .errorUntrustedCertificate
        case .unauthorized: .errorUnauthorized
        case let .daemon(_, body): body.code.messageKey
        case .http: .errorHttp
        case .invalidResponse: .errorInvalidResponse
        }
    }

    /// The refusal's `ErrorCode` raw value, or the HTTP status; `nil` before any answer.
    private var diagnosticCode: String? {
        if let code { return code.rawValue }
        return status.map { "HTTP \($0)" }
    }
}

extension ErrorCode {
    var messageKey: LwyKitStringKey {
        switch self {
        case .badRequest: .errorBadRequest
        case .unauthorized: .errorUnauthorized
        case .forbidden: .errorForbidden
        case .notFound: .errorNotFound
        case .conflict: .errorConflict
        case .payloadTooLarge: .errorPayloadTooLarge
        case .rateLimited: .errorRateLimited
        case .unsupported: .errorUnsupported
        case .internal: .errorInternal
        case .upstream: .errorUpstream
        case .unavailable: .errorUnavailable
        case .timeout: .errorTimeout
        }
    }
}

/// The connection form's failures read as the form's own wording.
extension ClientSessionError: UserFacingErrorConvertible {
    public var userFacingError: UserFacingError {
        UserFacingError(title: L.key(messageKey))
    }

    var messageKey: LwyKitStringKey {
        switch self {
        case .invalidEndpoint: .workspaceInvalidEndpoint
        case .missingToken: .workspaceInvalidToken
        case .invalidToken: .workspaceTokenRejected
        case .unreachable: .workspaceUnreachable
        }
    }
}
