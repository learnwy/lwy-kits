import Foundation

/// The units a person measures in (`@learnwy/presentation`'s `measurement`).
public enum MeasurementPreference: String, CaseIterable, Sendable {
    case system, metric, us, imperial
}

/// The temperature scale a person reads (`temperature`).
public enum TemperaturePreference: String, CaseIterable, Sendable {
    case system, celsius, fahrenheit
}

/// The clock a person reads (`hourCycle`): 12-hour or 24-hour.
public enum HourCyclePreference: String, CaseIterable, Sendable {
    case system, h12, h23
}

/// The first day of a person's week (`weekStart`).
public enum WeekStartPreference: String, CaseIterable, Sendable {
    case system, monday, sunday, saturday
}

/// One of the person-wide regional preferences, named as the web vocabulary names it.
public enum RegionalField: String, CaseIterable, Sendable {
    case region, timeZone, currency, measurement, temperature, hourCycle, weekStart

    /// The choice every field has: follow the platform or the resolved country.
    public static let system = "system"

    /// The `UserDefaults` key of the stored choice (`lwy.region`, `lwy.timeZone`, ...).
    public var storageKey: String { "lwy.\(rawValue)" }

    /// Every choice of the field, `system` first.
    public var choices: [String] { Self.table[self] ?? [Self.system] }

    /// Whether `value` is exactly one of the field's choices.
    public func accepts(_ value: String) -> Bool {
        Self.accepted[self]?.contains(value) ?? false
    }

    private static let table: [RegionalField: [String]] = [
        .region: [system] + RegionalSettings.regionCodes,
        .timeZone: [system] + RegionalSettings.timeZoneIDs,
        .currency: [system] + RegionalSettings.currencyCodes,
        .measurement: MeasurementPreference.allCases.map(\.rawValue),
        .temperature: TemperaturePreference.allCases.map(\.rawValue),
        .hourCycle: HourCyclePreference.allCases.map(\.rawValue),
        .weekStart: WeekStartPreference.allCases.map(\.rawValue),
    ]

    private static let accepted = table.mapValues(Set.init)
}

/// The person-wide regional preferences beside the language: country, time zone, currency,
/// units, temperature, clock, and first day of the week. Each holds a choice of the web
/// vocabulary (`@learnwy/presentation`'s `preferenceChoices`), `system` included; a page resolves
/// `system` against its own platform. A value outside the vocabulary becomes `system`, so a
/// hand-edited or older stored value never reaches a page.
public struct RegionalSettings: Equatable, Sendable {
    /// `system` or an ISO 3166-1 alpha-2 code of ``Country/all``.
    public let region: String
    /// `system` or an IANA zone id: a zone of ``Country/all`` or `UTC`.
    public let timeZone: String
    /// `system` or an ISO 4217 code that is a legal tender of ``Country/all``.
    public let currency: String
    public let measurement: MeasurementPreference
    public let temperature: TemperaturePreference
    public let hourCycle: HourCyclePreference
    public let weekStart: WeekStartPreference

    /// Every choice `system`.
    public static let system = RegionalSettings()

    /// The country codes of the dataset, sorted.
    public static let regionCodes = Country.all.map(\.alpha2).sorted()
    /// Every zone the dataset assigns a country, plus `UTC`, sorted.
    public static let timeZoneIDs = Set(["UTC"] + Country.all.flatMap(\.timeZones)).sorted()
    /// Every legal-tender currency of the dataset, sorted.
    public static let currencyCodes = Set(Country.all.flatMap(\.currencies)).sorted()

    /// Accepts raw stored strings; each value outside its field's vocabulary becomes `system`.
    public init(region: String = RegionalField.system, timeZone: String = RegionalField.system,
                currency: String = RegionalField.system, measurement: String = RegionalField.system,
                temperature: String = RegionalField.system, hourCycle: String = RegionalField.system,
                weekStart: String = RegionalField.system) {
        self.region = Self.choice(.region, region)
        self.timeZone = Self.choice(.timeZone, timeZone)
        self.currency = Self.choice(.currency, currency)
        self.measurement = MeasurementPreference(rawValue: measurement) ?? .system
        self.temperature = TemperaturePreference(rawValue: temperature) ?? .system
        self.hourCycle = HourCyclePreference(rawValue: hourCycle) ?? .system
        self.weekStart = WeekStartPreference(rawValue: weekStart) ?? .system
    }

    /// The stored choices (``RegionalField/storageKey``); a missing or unknown value is `system`.
    public static func load(_ defaults: UserDefaults = .standard) -> RegionalSettings {
        func stored(_ field: RegionalField) -> String {
            defaults.string(forKey: field.storageKey) ?? RegionalField.system
        }
        return RegionalSettings(region: stored(.region), timeZone: stored(.timeZone), currency: stored(.currency),
                                measurement: stored(.measurement), temperature: stored(.temperature),
                                hourCycle: stored(.hourCycle), weekStart: stored(.weekStart))
    }

    /// The field's choice as the web vocabulary spells it.
    public subscript(field: RegionalField) -> String {
        switch field {
        case .region: region
        case .timeZone: timeZone
        case .currency: currency
        case .measurement: measurement.rawValue
        case .temperature: temperature.rawValue
        case .hourCycle: hourCycle.rawValue
        case .weekStart: weekStart.rawValue
        }
    }

    private static func choice(_ field: RegionalField, _ value: String) -> String {
        field.accepts(value) ? value : RegionalField.system
    }
}
