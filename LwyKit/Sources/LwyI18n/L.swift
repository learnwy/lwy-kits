import Foundation
import os

/// Localization entry point: the **only** place that knows which bundle holds the string resources.
///
/// Why it exists: otherwise every call site would have to write
/// `LocalizedStringResource("k", bundle: .atURL(<catalog bundle>.bundleURL))`, which is long and
/// repetitive, and `Bundle.module` is valid only **inside the target that defines it**; a caller
/// that writes this line across packages silently gets the wrong bundle (no translation found,
/// falling back to the key itself). Funneled into one function, call sites just write
/// `L.key("theme.system")`.
///
/// The kit holds the mechanics only. The product owns the string catalog and registers the bundle
/// that contains it once at startup with `L.register(bundle:)`, before any view or feature builds
/// a resource: a resource records its bundle when it is created.
public enum L {
    private static let registered = OSAllocatedUnfairLock<Bundle>(initialState: .main)

    /// The bundle holding the resources: the one a product registered, `Bundle.main` until then.
    public static var bundle: Bundle { registered.withLock { $0 } }

    /// Makes `bundle` the source of every later `L.key` and `L.string`. Registering the same bundle
    /// again is harmless, so each entry point of a product may register it.
    public static func register(bundle: Bundle) {
        registered.withLock { $0 = bundle }
    }

    /// Looks up a localized resource by key in the registered bundle.
    public static func key(_ k: String.LocalizationValue, locale: Locale = AppLanguage.load().locale) -> LocalizedStringResource {
        LocalizedStringResource(k, locale: locale, bundle: .atURL(bundle.bundleURL))
    }

    /// Gets a plain `String` (for non-SwiftUI uses: notification text, menu items, logs).
    ///
    /// For a key with a plural block the result is the localized format (`%#@n@ ...`) and still
    /// carries the catalog's compiled plural rule, so the generated accessor's
    /// `String(format: L.string(key, locale:), locale:, ...)` picks the locale's form. Pass it to
    /// `String(format:)` as is: a format rebuilt from its characters loses the rule
    /// (`PluralFormatTests`).
    public static func string(_ k: String.LocalizationValue, locale: Locale = AppLanguage.load().locale) -> String {
        String(localized: key(k, locale: locale))
    }

    /// Looks up one of the keys the kit renders (`LwyKitStringKey`, generated from the kit's key
    /// contract, which every product's catalog satisfies).
    public static func key(_ k: LwyKitStringKey, locale: Locale = AppLanguage.load().locale) -> LocalizedStringResource {
        key(String.LocalizationValue(k.rawValue), locale: locale)
    }

    /// A kit key as a plain `String`.
    public static func string(_ k: LwyKitStringKey, locale: Locale = AppLanguage.load().locale) -> String {
        String(localized: key(k, locale: locale))
    }

    /// A resource (a product's generated accessor) as a plain `String` in `locale`. Disfavored so
    /// that a string literal still selects the `String.LocalizationValue` overload (tests look up
    /// raw keys; `LocalizedStringResource` is also expressible by a literal).
    @_disfavoredOverload
    public static func string(_ resource: LocalizedStringResource, locale: Locale = AppLanguage.load().locale) -> String {
        var resource = resource
        resource.locale = locale
        return String(localized: resource)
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
// just shows the raw key in the UI, and often only on some rarely used path. The kit's keys are
// the generated `LwyKitStringKey` cases (`L.key(.themeSystem)`), and a product's are its own
// generated accessors; the SwiftLint rule `no_raw_l10n_key` rejects a quoted key.

public extension L {
    // Theme
    static var themeSystem: LocalizedStringResource { key(.themeSystem) }
    static var themeLight: LocalizedStringResource { key(.themeLight) }
    static var themeDark: LocalizedStringResource { key(.themeDark) }

    // Connection state
    static var connConnected: LocalizedStringResource { key(.connConnected) }
    static var connOffline: LocalizedStringResource { key(.connOffline) }
    static var connUnauthorized: LocalizedStringResource { key(.connUnauthorized) }
    static var connFingerprintMismatch: LocalizedStringResource { key(.connFingerprintMismatch) }
}
