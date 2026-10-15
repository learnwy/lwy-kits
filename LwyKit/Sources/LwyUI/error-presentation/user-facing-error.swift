import Foundation
import LwyCore
import LwyI18n

/// A failure as the user sees it: a title and an optional explanation from the string catalog,
/// and a diagnostic code that is safe to show and to log. Views never show an error's
/// `localizedDescription` or `String(describing:)` (SwiftLint `no_localized_description`): those
/// can carry paths, identifiers, and server text, and they ignore the app's language.
///
/// A typed error says how it reads by conforming to ``UserFacingErrorConvertible``; any other
/// error reads as the generic "something went wrong" with its domain and code. The surface picks
/// the presentation: ``ErrorBanner`` above the content it concerns, ``InlineErrorText`` beside the
/// control that failed, or `.errorAlert(_:)` for a failure that interrupts.
public struct UserFacingError: Error, Sendable {
    public let title: LocalizedStringResource
    public let message: LocalizedStringResource?
    /// A stable diagnostic code (`ErrorCode` raw value, `NSCocoaErrorDomain#4`), shown in small
    /// print so a report can name the failure; never user content.
    public let code: String?

    public init(title: LocalizedStringResource, message: LocalizedStringResource? = nil, code: String? = nil) {
        self.title = title
        self.message = message
        self.code = code
    }

    /// `error` as the user sees it: its own reading when it is ``UserFacingErrorConvertible``,
    /// otherwise `fallback` (the surface's "could not …" wording) or the generic title, with the
    /// error's domain and code.
    public init(_ error: any Error, fallback: LocalizedStringResource? = nil) {
        if let known = error as? UserFacingError {
            self = known
        } else if let convertible = error as? UserFacingErrorConvertible {
            self = convertible.userFacingError
        } else {
            self.init(title: fallback ?? L.key(.errorUnexpectedTitle),
                      message: L.key(.errorUnexpectedMessage),
                      code: LwyLog.code(of: error))
        }
    }
}

/// An error that knows how it reads: the title and message keys of the product's or the kit's
/// catalog, never a message composed from the error's own text.
public protocol UserFacingErrorConvertible: Error {
    var userFacingError: UserFacingError { get }
}
