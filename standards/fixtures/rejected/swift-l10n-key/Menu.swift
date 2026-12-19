import Foundation

// Rejected fixture: a raw localization key (custom rule no_raw_l10n_key); call sites use the
// generated accessor instead.
enum Menu {
    static var quit: String {
        String(localized: "menu.quit")
    }
}
