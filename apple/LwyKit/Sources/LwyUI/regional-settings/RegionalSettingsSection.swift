import LwyCore
import LwyI18n
import SwiftUI

/// The settings section of the person-wide regional preferences: country, time zone, currency,
/// units, temperature, clock, and first day of the week, each with a `system` choice. Country
/// and currency names come from `Locale` in the app's language; the catalog names the rest.
struct RegionalSettingsSection: View {
    private var regional = RegionalSettingsStorage()
    @AppStorage(AppLanguage.storageKey) private var language = AppLanguage.system.rawValue

    private struct Choice: Identifiable {
        let id: String
        let name: String
    }

    private var locale: Locale { (AppLanguage(rawValue: language) ?? .system).locale }

    private var countries: [Choice] {
        RegionalSettings.regionCodes
            .map { Choice(id: $0, name: locale.localizedString(forRegionCode: $0) ?? $0) }
            .sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }

    private var currencies: [Choice] {
        RegionalSettings.currencyCodes.map { code in
            Choice(id: code, name: locale.localizedString(forCurrencyCode: code).map { "\($0) (\(code))" } ?? code)
        }
    }

    var body: some View {
        Section {
            Picker(selection: regional.binding(.region)) {
                Text(L.key(.regionSystem)).tag(RegionalField.system)
                ForEach(countries) { Text($0.name).tag($0.id) }
            } label: { Text(L.key(.settingsCountry)) }
            Picker(selection: regional.binding(.timeZone)) {
                Text(L.key(.timeZoneSystem)).tag(RegionalField.system)
                ForEach(RegionalSettings.timeZoneIDs, id: \.self) { Text($0).tag($0) }
            } label: { Text(L.key(.settingsTimeZone)) }
            Picker(selection: regional.binding(.currency)) {
                Text(L.key(.currencySystem)).tag(RegionalField.system)
                ForEach(currencies) { Text($0.name).tag($0.id) }
            } label: { Text(L.key(.settingsCurrency)) }
            Picker(selection: regional.binding(.measurement)) {
                ForEach(MeasurementPreference.allCases, id: \.self) { Text($0.label).tag($0.rawValue) }
            } label: { Text(L.key(.settingsUnits)) }
            Picker(selection: regional.binding(.temperature)) {
                ForEach(TemperaturePreference.allCases, id: \.self) { Text($0.label).tag($0.rawValue) }
            } label: { Text(L.key(.settingsTemperature)) }
            Picker(selection: regional.binding(.hourCycle)) {
                ForEach(HourCyclePreference.allCases, id: \.self) { Text($0.label).tag($0.rawValue) }
            } label: { Text(L.key(.settingsClock)) }
            Picker(selection: regional.binding(.weekStart)) {
                ForEach(WeekStartPreference.allCases, id: \.self) { Text($0.label).tag($0.rawValue) }
            } label: { Text(L.key(.settingsWeekStart)) }
            Text(L.key(.settingsRegionFormatHint)).font(.caption).foregroundStyle(.secondary)
        } header: {
            Text(L.key(.settingsRegionFormat))
        }
    }
}

extension MeasurementPreference {
    var label: LocalizedStringResource {
        switch self {
        case .system: L.key(.measurementSystem)
        case .metric: L.key(.measurementMetric)
        case .us: L.key(.measurementUs)
        case .imperial: L.key(.measurementImperial)
        }
    }
}

extension TemperaturePreference {
    var label: LocalizedStringResource {
        switch self {
        case .system: L.key(.temperatureSystem)
        case .celsius: L.key(.temperatureCelsius)
        case .fahrenheit: L.key(.temperatureFahrenheit)
        }
    }
}

extension HourCyclePreference {
    var label: LocalizedStringResource {
        switch self {
        case .system: L.key(.hourCycleSystem)
        case .h12: L.key(.hourCycleH12)
        case .h23: L.key(.hourCycleH23)
        }
    }
}

extension WeekStartPreference {
    var label: LocalizedStringResource {
        switch self {
        case .system: L.key(.weekStartSystem)
        case .monday: L.key(.weekStartMonday)
        case .sunday: L.key(.weekStartSunday)
        case .saturday: L.key(.weekStartSaturday)
        }
    }
}
