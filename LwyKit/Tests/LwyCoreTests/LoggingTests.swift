import Foundation
@testable import LwyCore
import Testing

@Suite("Logging")
struct LoggingTests {
    @Test("An error code keeps the domain and code and drops the message, user info, and paths")
    func errorCode() {
        let error = NSError(domain: NSCocoaErrorDomain, code: 4, userInfo: [
            NSLocalizedDescriptionKey: "The file /Users/someone/private.txt does not exist.",
            NSFilePathErrorKey: "/Users/someone/private.txt",
        ])
        let code = LwyLog.code(of: error)
        #expect(code == "NSCocoaErrorDomain#4")
        #expect(!code.contains("/"))
    }

    @Test("A Swift error is reported by its bridged domain and case code")
    func swiftError() {
        enum Failure: Error { case first, second }
        let code = LwyLog.code(of: Failure.second)
        #expect(code.hasSuffix("#1"))
        #expect(code.contains("Failure"))
    }

    @Test("The subsystem is the product's; the category names the logger")
    func subsystem() {
        let log = LwyLog(subsystem: "com.example.app")
        #expect(log.subsystem == "com.example.app")
        _ = log.logger("menu-bar-count")
    }
}
