import SwiftUI

/// 图标常量——**唯一**允许出现 SF Symbol 名字字符串的地方（AC-22）。
///
/// 散落的 `Image(systemName: "doc.on.clipboard")` 有两个问题：拼错只在运行时表现为空白，
/// 且换图标要全局搜字符串。收口后拼错即编译失败，换图标只改一处。
public enum Icon {
    // 功能入口
    public static let clipboard = "doc.on.clipboard"
    public static let screenshot = "camera.viewfinder"
    public static let entities = "cube.box"
    public static let models = "brain"
    public static let events = "list.bullet.rectangle"
    public static let settings = "gearshape"

    // 状态
    public static let connected = "checkmark.circle.fill"
    public static let offline = "wifi.slash"
    public static let warning = "exclamationmark.triangle.fill"

    /// 菜单栏状态项图标。
    ///
    /// **必须是 template（模板）渲染**：状态栏背景随系统明暗与壁纸变化，
    /// 非模板图标在深色菜单栏上会瞎眼。SF Symbol 默认即模板行为。
    public static let menuBar = "square.stack.3d.up"

    public static func image(_ name: String) -> Image { Image(systemName: name) }
}
