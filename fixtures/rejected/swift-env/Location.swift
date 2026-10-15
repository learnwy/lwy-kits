import Foundation

// Rejected fixture: library code must take the environment as a parameter, not read it from the
// process (custom rule no_ambient_environment).
func homeDirectory() -> String? {
    ProcessInfo.processInfo.environment["HOME"]
}
