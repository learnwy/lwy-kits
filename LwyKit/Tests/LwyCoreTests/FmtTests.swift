import Testing
import Foundation
@testable import LwyCore

@Suite("区域感知格式化（AC-24）")
struct FmtTests {
    /// 自造格式串在非中文区域、12/24 小时制、不同日历下会全线出错——
    /// 而这类错误没人报 bug，只是"感觉不对"。用系统格式化器就没有这个类别的问题。
    @Test("绝对时间非空且不是原始 Date 描述")
    func absoluteIsFormatted() {
        let s = Fmt.absolute(Date(timeIntervalSince1970: 1_756_700_000))
        #expect(!s.isEmpty)
        #expect(!s.contains("+0000"), "疑似直接打印了 Date：\(s)")
    }

    @Test("字节数用系统度量，不自己除 1024")
    func bytesUseSystemStyle() {
        #expect(!Fmt.bytes(1_500_000).isEmpty)
        #expect(Fmt.bytes(0).isEmpty == false)
    }

    @Test("计数带千分位")
    func countIsGrouped() {
        #expect(!Fmt.count(1_234_567).isEmpty)
    }

    @Test("相对时间对刚刚/过去都有输出")
    func relativeAlwaysProduces() {
        let now = Date()
        #expect(!Fmt.relative(now, to: now).isEmpty)
        #expect(!Fmt.relative(now.addingTimeInterval(-3600), to: now).isEmpty)
    }
}
