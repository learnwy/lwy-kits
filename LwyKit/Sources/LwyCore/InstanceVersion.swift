import Foundation

/// 实例版本身份——用于「新旧实例谁该活下来」的仲裁。
///
/// 为什么要比版本而不是简单"先到先得"：开发期你刚构建了新代码去跑，
/// 结果被几小时前启动的旧实例挡住，跑的还是旧行为——这正是最容易误判
/// "我的修改没生效"的场景（本项目已经踩过一次：旧二进制在跑，
/// 新修复看起来"没效果"）。
public struct InstanceVersion: Sendable, Equatable, Comparable {
    /// `CFBundleShortVersionString`，如 "0.1.0"。
    public let marketing: String
    /// `CFBundleVersion`（构建号），如 "42"。
    public let build: String
    /// 可执行文件的修改时间——**开发期真正有区分度的那一维**：
    /// 版本号在迭代中往往不变，但每次重新构建 mtime 都会前进。
    public let builtAt: Date

    public init(marketing: String, build: String, builtAt: Date) {
        self.marketing = marketing
        self.build = build
        self.builtAt = builtAt
    }

    /// 比较顺序：marketing（语义化）→ build（数值）→ builtAt。
    ///
    /// 前两维覆盖发布版，第三维覆盖开发期（版本号不动、只有构建时间在走）。
    public static func < (a: InstanceVersion, b: InstanceVersion) -> Bool {
        let m = compareSemantic(a.marketing, b.marketing)
        if m != .orderedSame { return m == .orderedAscending }
        let ab = Int(a.build) ?? 0, bb = Int(b.build) ?? 0
        if ab != bb { return ab < bb }
        // 容忍 1 秒抖动：文件系统时间戳精度与拷贝行为都可能带来微小差异，
        // 差得太少就当"同龄"，避免来回互杀。
        if abs(a.builtAt.timeIntervalSince(b.builtAt)) < 1 { return false }
        return a.builtAt < b.builtAt
    }

    /// 语义化版本比较。`"0.10.0" > "0.9.0"`——字符串比较会给出相反的错误答案。
    static func compareSemantic(_ x: String, _ y: String) -> ComparisonResult {
        let xs = x.split(separator: ".").map { Int($0) ?? 0 }
        let ys = y.split(separator: ".").map { Int($0) ?? 0 }
        for i in 0..<max(xs.count, ys.count) {
            let a = i < xs.count ? xs[i] : 0
            let b = i < ys.count ? ys[i] : 0
            if a != b { return a < b ? .orderedAscending : .orderedDescending }
        }
        return .orderedSame
    }

    /// 本进程的版本。
    public static func current(bundle: Bundle = .main) -> InstanceVersion {
        let info = bundle.infoDictionary ?? [:]
        let exe = bundle.executableURL
        let mtime = exe.flatMap {
            (try? FileManager.default.attributesOfItem(atPath: $0.path))?[.modificationDate] as? Date
        }
        return InstanceVersion(
            marketing: info["CFBundleShortVersionString"] as? String ?? "0",
            build: info["CFBundleVersion"] as? String ?? "0",
            builtAt: mtime ?? .distantPast)
    }

    /// 另一个已运行实例的版本（由其 bundle URL 读取）。
    public static func of(bundleURL: URL) -> InstanceVersion? {
        guard let b = Bundle(url: bundleURL) else { return nil }
        return current(bundle: b)
    }

    /// 人类可读，用于日志——出问题时要能一眼看出谁新谁旧。
    public var describe: String {
        let f = ISO8601DateFormatter()
        return "\(marketing) (\(build)) built \(f.string(from: builtAt))"
    }
}

/// 仲裁结果。
public enum InstanceDecision: Sendable, Equatable {
    /// 本实例继续，并应替换掉对方。
    case takeOver
    /// 本实例让位；调用方应**激活对方并请它显示主窗口**，然后退出。
    case yield
}

public enum InstanceArbiter {
    /// 谁该活下来。
    ///
    /// 规则：**版本新的赢**。同版本时保留已在运行的那个（避免无谓重启，
    /// 也避免双击图标把正在用的实例杀掉）。
    public static func decide(mine: InstanceVersion, theirs: InstanceVersion?) -> InstanceDecision {
        guard let theirs else { return .takeOver }   // 没有别人，直接跑
        return mine > theirs ? .takeOver : .yield
    }
}
