import LwyCore
import SwiftUI

/// The stored regional preferences (LwyCore's `RegionalField.storageKey`) as a view property: a view that
/// reads ``settings`` updates when any of them changes, so an embedded page reloads with the
/// new hint.
public struct RegionalSettingsStorage: DynamicProperty {
    @AppStorage(RegionalField.region.storageKey) private var region = RegionalField.system
    @AppStorage(RegionalField.timeZone.storageKey) private var timeZone = RegionalField.system
    @AppStorage(RegionalField.currency.storageKey) private var currency = RegionalField.system
    @AppStorage(RegionalField.measurement.storageKey) private var measurement = RegionalField.system
    @AppStorage(RegionalField.temperature.storageKey) private var temperature = RegionalField.system
    @AppStorage(RegionalField.hourCycle.storageKey) private var hourCycle = RegionalField.system
    @AppStorage(RegionalField.weekStart.storageKey) private var weekStart = RegionalField.system

    public init() {}

    /// The stored choices; an unknown stored value reads as `system`.
    public var settings: RegionalSettings {
        RegionalSettings(region: region, timeZone: timeZone, currency: currency, measurement: measurement,
                         temperature: temperature, hourCycle: hourCycle, weekStart: weekStart)
    }

    /// The field's validated choice, writing back to its key.
    public func binding(_ field: RegionalField) -> Binding<String> {
        let stored = storage(field)
        return Binding(get: { field.accepts(stored.wrappedValue) ? stored.wrappedValue : RegionalField.system },
                       set: { if field.accepts($0) { stored.wrappedValue = $0 } })
    }

    private func storage(_ field: RegionalField) -> Binding<String> {
        switch field {
        case .region: $region
        case .timeZone: $timeZone
        case .currency: $currency
        case .measurement: $measurement
        case .temperature: $temperature
        case .hourCycle: $hourCycle
        case .weekStart: $weekStart
        }
    }
}
