import Foundation
import os

/// One `os.Logger` namespace per product subsystem; a feature asks it for a logger per category.
///
/// Privacy rule for every message logged through it: never log identifiers (user, device, session,
/// request, or record ids), file paths or URLs, request or response bodies, tokens, or any user
/// content, and never an error's `localizedDescription` (it can carry all of these). Log static
/// event names, error codes (``code(of:)``), and counts only, and mark exactly those values
/// `privacy: .public`; anything else keeps the default private redaction.
public struct LwyLog: Sendable {
    /// The reverse-DNS subsystem, owned by the product (for example its bundle identifier prefix).
    public let subsystem: String

    public init(subsystem: String) {
        self.subsystem = subsystem
    }

    /// A logger for one category, a short kebab-case name of the feature or component.
    public func logger(_ category: String) -> Logger {
        Logger(subsystem: subsystem, category: category)
    }

    /// An error reduced to its domain and code (`NSCocoaErrorDomain#4`), safe to log publicly: the
    /// message, user info, and any underlying paths are dropped.
    public static func code(of error: Error) -> String {
        let failure = error as NSError
        return "\(failure.domain)#\(failure.code)"
    }
}
