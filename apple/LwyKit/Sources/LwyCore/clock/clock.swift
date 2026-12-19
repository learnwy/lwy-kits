import Foundation
import os

/// Where code reads the time. Library code takes a clock as a parameter and never reads
/// `Date()`, `Date.now`, or the system uptime itself (SwiftLint `no_ambient_clock`), so a test
/// injects a ``FixedClock`` and gets the same answer on every run.
public protocol LwyClock: Sendable {
    /// The wall-clock time: timestamps that are stored, shown, or compared with another device.
    var now: Date { get }
    /// Seconds since the device booted, monotonic: deadlines and elapsed durations, which a
    /// wall-clock change must not stretch or shorten.
    var uptime: TimeInterval { get }
}

/// The device's clocks.
public struct SystemClock: LwyClock {
    public init() {}

    public var now: Date { Date() }
    public var uptime: TimeInterval { ProcessInfo.processInfo.systemUptime }
}

/// A clock that only moves when told to; for tests and previews.
public final class FixedClock: LwyClock {
    private let state: OSAllocatedUnfairLock<(now: Date, uptime: TimeInterval)>

    public init(now: Date = Date(timeIntervalSince1970: 0), uptime: TimeInterval = 0) {
        state = OSAllocatedUnfairLock(initialState: (now, uptime))
    }

    public var now: Date { state.withLock { $0.now } }
    public var uptime: TimeInterval { state.withLock { $0.uptime } }

    /// Moves both clocks forward by `seconds`.
    public func advance(by seconds: TimeInterval) {
        state.withLock { $0 = ($0.now.addingTimeInterval(seconds), $0.uptime + seconds) }
    }
}
