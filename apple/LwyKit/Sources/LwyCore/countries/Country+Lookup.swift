import Foundation

/// Lookups over the generated ``Country/all`` table (lwy-design's `design/countries.json`).
/// Names are never stored: ``Country/localizedName(in:)`` asks `Locale`, so they follow the
/// reader's language.
public extension Country {
    private static let byCode = Dictionary(uniqueKeysWithValues: all.map { ($0.alpha2, $0) })

    /// The country with an alpha-2 code (any case), or `nil` for a code the dataset lacks.
    static func find(_ alpha2: String) -> Country? {
        byCode[alpha2.uppercased()]
    }

    /// The country whose zone list includes `zone` (zone.tab gives each zone one country).
    static func of(timeZone zone: String) -> Country? {
        all.first { $0.timeZones.contains(zone) }
    }

    /// The country's name in `locale`, from the system's CLDR data; `nil` when it has none.
    func localizedName(in locale: Locale) -> String? {
        locale.localizedString(forRegionCode: alpha2)
    }
}
