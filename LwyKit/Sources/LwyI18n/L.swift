import Foundation

/// Localization entry point: the **only** place that knows which bundle holds the string resources.
///
/// Why it exists: otherwise every call site would have to write
/// `LocalizedStringResource("k", bundle: .atURL(Bundle.module.bundleURL))`, which is long and
/// repetitive, and `Bundle.module` is valid only **inside the target that defines it**; a caller
/// that writes this line across packages silently gets the wrong bundle (no translation found,
/// falling back to the key itself). Funneled into one function, call sites just write
/// `L.themeSystem`.
public enum L {
    /// The bundle holding the resources. `Bundle.module` resolves inside this target, hence only here.
    public static let bundle = Bundle.module

    /// Looks up a localized resource by key. Internal use; externally prefer the named constants
    /// below (typos are caught at compile time).
    public static func key(_ k: String.LocalizationValue, locale: Locale = AppLanguage.load().locale) -> LocalizedStringResource {
        LocalizedStringResource(k, locale: locale, bundle: .atURL(bundle.bundleURL))
    }

    /// Gets a plain `String` (for non-SwiftUI uses: notification text, menu items, logs).
    public static func string(_ k: String.LocalizationValue, locale: Locale = AppLanguage.load().locale) -> String {
        String(localized: key(k, locale: locale))
    }
}

public extension Bundle {
    /// The bundle holding the copy resources.
    ///
    /// This one symbol is exposed so that cross-package callers **never** write `Bundle.module`
    /// themselves: that resolves to the caller's own bundle, finds no translation, and silently
    /// falls back to the key itself.
    static var lwyI18n: Bundle { L.bundle }
}

// MARK: - Named constants

//
// Why call sites do not write string keys directly: a mistyped key does not fail to compile, it
// just shows the raw key in the UI, and often only on some rarely used path. Named constants
// move this class of error to compile time.

public extension L {
    // Theme
    static var themeSystem: LocalizedStringResource { key("theme.system") }
    static var themeLight: LocalizedStringResource { key("theme.light") }
    static var themeDark: LocalizedStringResource { key("theme.dark") }

    // Connection state
    static var connConnected: LocalizedStringResource { key("conn.connected") }
    static var connOffline: LocalizedStringResource { key("conn.offline") }
    static var connUnauthorized: LocalizedStringResource { key("conn.unauthorized") }
    static var connFingerprintMismatch: LocalizedStringResource { key("conn.fingerprintMismatch") }
}
