import Foundation
import LwyI18n

/// A small synthetic string catalog for the kit's own tests. A product registers its real
/// catalog; the tests register this one to exercise `L` against translated entries.
public enum TestStrings {
    public static let bundle = Bundle.module

    public static func register() {
        L.register(bundle: bundle)
    }
}
