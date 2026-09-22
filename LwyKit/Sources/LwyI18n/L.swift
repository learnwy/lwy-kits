import Foundation

/// 本地化入口——**唯一**知道字符串资源住在哪个 bundle 的地方。
///
/// 存在理由：不这样做的话，每个调用点都要写
/// `LocalizedStringResource("k", bundle: .atURL(Bundle.module.bundleURL))`——
/// 又长又重复，且 `Bundle.module` 只在**定义它的那个 target 内部**有效，
/// 调用方一旦跨包写这行就会静默取到错误的 bundle（拿不到译文，回退成 key 本身）。
/// 收口成一个函数后，调用点只写 `L.themeSystem`。
public enum L {
    /// 资源所在 bundle。`Bundle.module` 在此 target 内解析，故只此一处。
    public static let bundle = Bundle.module

    /// 按 key 取本地化资源。内部用；对外优先用下面的具名常量（编译期防拼错）。
    public static func key(_ k: String.LocalizationValue, locale: Locale = AppLanguage.load().locale) -> LocalizedStringResource {
        LocalizedStringResource(k, locale: locale, bundle: .atURL(bundle.bundleURL))
    }

    /// 取纯 `String`（用于非 SwiftUI 场景：通知文案、菜单项、日志）。
    public static func string(_ k: String.LocalizationValue, locale: Locale = AppLanguage.load().locale) -> String {
        String(localized: key(k, locale: locale))
    }
}

public extension Bundle {
    /// 文案资源所在 bundle。
    ///
    /// 对外暴露这一个符号，是为了让跨包调用方**永远不要**自己写 `Bundle.module`
    /// ——那会解析到调用方自己的 bundle，查不到译文就静默回退成 key 本身。
    static var lwyI18n: Bundle { L.bundle }
}

// MARK: - 具名常量
//
// 为什么不让调用点直接写字符串 key：拼错 key 不会编译失败，只会在界面上显示原始 key
// ——而且往往只在某个少见路径上才被发现。具名常量把这类错误提前到编译期。

public extension L {
    // 主题
    static var themeSystem: LocalizedStringResource { key("theme.system") }
    static var themeLight: LocalizedStringResource { key("theme.light") }
    static var themeDark: LocalizedStringResource { key("theme.dark") }

    // 连接态
    static var connConnected: LocalizedStringResource { key("conn.connected") }
    static var connOffline: LocalizedStringResource { key("conn.offline") }
    static var connUnauthorized: LocalizedStringResource { key("conn.unauthorized") }
    static var connFingerprintMismatch: LocalizedStringResource { key("conn.fingerprintMismatch") }
}
