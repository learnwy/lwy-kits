import Foundation
import os

/// One `os.Logger` namespace per product subsystem; a feature asks it for a logger per category.
///
/// Privacy rule for every message logged through it: never log identifiers (user, device, session,
/// request, or record ids), file paths or URLs, request or response bodies, tokens, or any user
/// content, and never an error's `localizedDescription` (it can carry all of these). Log static
/// event names, error codes (``code(of:)``), and counts only, and mark exactly those values
/// `privacy: .public`; anything else keeps the default private redaction.
///
/// There is one subsystem per bundle: ``LwyLog/kit`` for the kit's own code, whichever app hosts
/// it, and ``LwyLog/app`` for the code an app bundle compiles in. Code logs through one of the two; the
/// `no_log_subsystem_literal` SwiftLint rule rejects any other `LwyLog(subsystem:)` or
/// `Logger(subsystem:)` spelling.
public struct LwyLog: Sendable {
    /// The reverse-DNS subsystem.
    public let subsystem: String

    public init(subsystem: String) {
        self.subsystem = subsystem
    }

    /// The kit's own subsystem.
    public static let kit = LwyLog(subsystem: "learnwy.lwy-apple")

    /// The running app bundle's subsystem: its bundle identifier, so each app and helper bundle
    /// logs under its own name (`com.learnwy.lwy.mac`, its `.dev` build, the menu bar helper).
    public static let app = LwyLog(subsystem: Bundle.main.bundleIdentifier ?? "lwy")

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
