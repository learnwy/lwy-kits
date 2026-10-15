import Foundation

/// Accepted fixture: the app entry reads the environment and injects it into library code
/// (no_ambient_environment allows `*App.swift`, `main.swift`, and `*Delegate.swift`).
enum ExampleApp {
    static func home() -> String? {
        ProcessInfo.processInfo.environment["HOME"]
    }
}
