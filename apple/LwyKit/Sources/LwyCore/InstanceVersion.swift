import Foundation

/// Instance version identity, used to arbitrate "which of the old and new instances survives".
///
/// Why compare versions instead of a simple "first come, first served": during development you
/// just built new code and run it, only to be blocked by an old instance started hours ago, so you
/// still see the old behavior. That is exactly the scenario most likely to be misread as "my
/// change had no effect" (this project was bitten once: the old binary was running and the new
/// fix seemed to "do nothing").
public struct InstanceVersion: Sendable, Equatable, Comparable {
    /// `CFBundleShortVersionString`, e.g. "0.1.0".
    public let marketing: String
    /// `CFBundleVersion` (build number), e.g. "42".
    public let build: String
    /// The executable's modification time: **the dimension that actually discriminates during
    /// development**: the version number often stays the same across iterations, but the mtime
    /// advances on every rebuild.
    public let builtAt: Date

    public init(marketing: String, build: String, builtAt: Date) {
        self.marketing = marketing
        self.build = build
        self.builtAt = builtAt
    }

    /// Comparison order: marketing (semantic) → build (numeric) → builtAt.
    ///
    /// The first two dimensions cover release builds; the third covers development (the version
    /// number stays put and only the build time moves).
    public static func < (a: InstanceVersion, b: InstanceVersion) -> Bool {
        let m = compareSemantic(a.marketing, b.marketing)
        if m != .orderedSame { return m == .orderedAscending }
        let ab = Int(a.build) ?? 0, bb = Int(b.build) ?? 0
        if ab != bb { return ab < bb }
        // Tolerate 1 second of jitter: filesystem timestamp precision and copy behavior can both
        // introduce tiny differences; a gap this small counts as "same age", avoiding instances
        // killing each other back and forth.
        if abs(a.builtAt.timeIntervalSince(b.builtAt)) < 1 { return false }
        return a.builtAt < b.builtAt
    }

    /// Semantic version comparison. `"0.10.0" > "0.9.0"`: string comparison gives the opposite, wrong answer.
    static func compareSemantic(_ x: String, _ y: String) -> ComparisonResult {
        let xs = x.split(separator: ".").map { Int($0) ?? 0 }
        let ys = y.split(separator: ".").map { Int($0) ?? 0 }
        for i in 0 ..< max(xs.count, ys.count) {
            let a = i < xs.count ? xs[i] : 0
            let b = i < ys.count ? ys[i] : 0
            if a != b { return a < b ? .orderedAscending : .orderedDescending }
        }
        return .orderedSame
    }

    /// The version of this process.
    public static func current(bundle: Bundle = .main) -> InstanceVersion {
        let info = bundle.infoDictionary ?? [:]
        let exe = bundle.executableURL
        let mtime = exe.flatMap {
            (try? FileManager.default.attributesOfItem(atPath: $0.path))?[.modificationDate] as? Date
        }
        return InstanceVersion(
            marketing: info["CFBundleShortVersionString"] as? String ?? "0",
            build: info["CFBundleVersion"] as? String ?? "0",
            builtAt: mtime ?? .distantPast
        )
    }

    /// The version of another running instance (read from its bundle URL).
    public static func of(bundleURL: URL) -> InstanceVersion? {
        guard let b = Bundle(url: bundleURL) else { return nil }
        return current(bundle: b)
    }

    /// Human-readable, for logs: when something goes wrong you should see at a glance which is newer.
    public var describe: String {
        let f = ISO8601DateFormatter()
        return "\(marketing) (\(build)) built \(f.string(from: builtAt))"
    }
}

/// Arbitration result.
public enum InstanceDecision: Sendable, Equatable {
    /// This instance continues and should replace the other one.
    case takeOver
    /// This instance yields; the caller should **activate the other instance and ask it to show
    /// its main window**, then exit.
    case yield
}

public enum InstanceArbiter {
    /// Which instance survives.
    ///
    /// Rule: **the newer version wins**. At the same version, keep the one already running
    /// (avoiding a pointless restart, and avoiding a double-click on the icon killing the
    /// instance in use).
    public static func decide(mine: InstanceVersion, theirs: InstanceVersion?) -> InstanceDecision {
        guard let theirs else { return .takeOver } // no other instance, just run
        return mine > theirs ? .takeOver : .yield
    }
}
