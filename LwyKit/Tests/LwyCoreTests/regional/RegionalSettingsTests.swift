import Foundation
import LwyCore
import Testing

@Suite("Regional settings")
struct RegionalSettingsTests {
    private static func defaults() throws -> UserDefaults {
        let suite = "lwy.regional-settings-tests.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defaults.removePersistentDomain(forName: suite)
        return defaults
    }

    @Test("Nothing stored reads as system for every field")
    func defaultsToSystem() throws {
        let loaded = try RegionalSettings.load(Self.defaults())
        #expect(loaded == .system)
        for field in RegionalField.allCases {
            #expect(loaded[field] == "system")
        }
    }

    @Test("Stored choices of the vocabulary load under the lwy keys")
    func loadsStoredChoices() throws {
        let defaults = try Self.defaults()
        let stored = ["lwy.region": "DE", "lwy.timeZone": "Europe/Berlin", "lwy.currency": "EUR",
                      "lwy.measurement": "imperial", "lwy.temperature": "celsius", "lwy.hourCycle": "h23",
                      "lwy.weekStart": "monday"]
        for (key, value) in stored {
            defaults.set(value, forKey: key)
        }
        let loaded = RegionalSettings.load(defaults)
        #expect(loaded.region == "DE" && loaded.timeZone == "Europe/Berlin" && loaded.currency == "EUR")
        #expect(loaded.measurement == .imperial && loaded.temperature == .celsius)
        #expect(loaded.hourCycle == .h23 && loaded.weekStart == .monday)
        #expect(Set(RegionalField.allCases.map(\.storageKey)) == Set(stored.keys))
    }

    @Test("A stored value outside the vocabulary reads as system")
    func unknownValuesBecomeSystem() throws {
        let defaults = try Self.defaults()
        let unknown = ["lwy.region": "de", "lwy.timeZone": "Mars/Base", "lwy.currency": "XYZ",
                       "lwy.measurement": "furlong", "lwy.temperature": "kelvin", "lwy.hourCycle": "h24",
                       "lwy.weekStart": "friday"]
        for (key, value) in unknown {
            defaults.set(value, forKey: key)
        }
        #expect(RegionalSettings.load(defaults) == .system)
    }

    @Test("The choices are system plus the dataset's codes, zones with UTC, and tenders")
    func vocabulary() {
        for field in RegionalField.allCases {
            #expect(field.choices.first == "system")
            #expect(field.accepts("system"))
            #expect(!field.accepts(""))
        }
        #expect(RegionalField.region.accepts("CN") && !RegionalField.region.accepts("ZZ"))
        #expect(RegionalField.timeZone.accepts("UTC") && RegionalField.timeZone.accepts("Asia/Shanghai"))
        #expect(RegionalField.currency.accepts("CNY") && RegionalField.currency.accepts("USD"))
        #expect(RegionalSettings.regionCodes == RegionalSettings.regionCodes.sorted())
        #expect(RegionalSettings.timeZoneIDs == RegionalSettings.timeZoneIDs.sorted())
        #expect(Set(RegionalSettings.currencyCodes).count == RegionalSettings.currencyCodes.count)
        #expect(RegionalField.measurement.choices == ["system", "metric", "us", "imperial"])
        #expect(RegionalField.weekStart.choices == ["system", "monday", "sunday", "saturday"])
    }
}
