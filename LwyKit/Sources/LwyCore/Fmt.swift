import Foundation

/// 区域感知格式化（AC-24）。
///
/// 存在理由：剪贴板历史与截图列表满屏时间戳。自造 `"yyyy-MM-dd HH:mm"` 会在
/// 非中文区域、12/24 小时制、不同日历下全线出错——而这类错误没人报 bug，只是"感觉不对"。
public enum Fmt {
    /// 列表里的相对时间："3 分钟前" / "3 minutes ago"。
    public static func relative(_ date: Date, to ref: Date = .now) -> String {
        date.formatted(.relative(presentation: .named))
            .isEmpty ? absolute(date) : date.formatted(.relative(presentation: .named))
    }

    /// 绝对时间（详情/悬浮提示）：随区域自动切 12/24 小时制。
    public static func absolute(_ date: Date) -> String {
        date.formatted(date: .abbreviated, time: .shortened)
    }

    /// 字节数："1.2 MB"——用系统度量，不自己除 1024。
    public static func bytes(_ count: Int) -> String {
        count.formatted(.byteCount(style: .file))
    }

    /// 整数（历史条数等）：带区域千分位。
    public static func count(_ n: Int) -> String { n.formatted(.number) }
}
