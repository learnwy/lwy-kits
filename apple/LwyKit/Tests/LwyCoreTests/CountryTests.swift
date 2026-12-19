import Foundation
import LwyCore
import Testing

@Suite("Country reference data (generated from lwy-design)")
struct CountryTests {
    private static func wholeMatch(_ pattern: String, _ text: String) throws -> Bool {
        let regex = try NSRegularExpression(pattern: "^(?:\(pattern))$")
        let range = NSRange(text.startIndex..., in: text)
        return regex.firstMatch(in: text, range: range) != nil
    }

    @Test("Every ISO 3166-1 code once, with unique alpha-3 and numeric codes")
    func codesAreUnique() {
        // Both alphabetical ends and the countries the kit's patterns cover: a truncated or
        // emptied table loses one of them. The total follows ISO 3166-1 and is not pinned.
        for code in ["AD", "CN", "DE", "GB", "JP", "US", "ZW"] {
            #expect(Country.find(code) != nil, "\(code)")
        }
        let total = Country.all.count
        #expect(Set(Country.all.map(\.alpha2)).count == total)
        #expect(Set(Country.all.map(\.alpha3)).count == total)
        #expect(Set(Country.all.map(\.numeric)).count == total)
        let zones = Country.all.flatMap(\.timeZones)
        #expect(Set(zones).count == zones.count)
    }

    @Test("Every zone is one the system knows")
    func zonesExist() {
        for country in Country.all {
            for zone in country.timeZones {
                #expect(TimeZone(identifier: zone) != nil, "\(country.alpha2) \(zone)")
            }
        }
    }

    @Test("Names come from Locale, in the reader's language")
    func namesComeFromLocale() throws {
        let english = Locale(identifier: "en")
        #expect(Country.find("us")?.localizedName(in: english) == "United States")
        let chinese = try #require(Country.find("JP")?.localizedName(in: Locale(identifier: "zh-Hans")))
        #expect(chinese != "JP" && !chinese.isEmpty)
        for country in Country.all {
            #expect(country.localizedName(in: english) != nil, "\(country.alpha2)")
        }
    }

    @Test("Lookups by code and by zone")
    func lookups() {
        #expect(Country.find("CN")?.alpha3 == "CHN")
        #expect(Country.find("XX") == nil)
        #expect(Country.of(timeZone: "America/Los_Angeles")?.alpha2 == "US")
        #expect(Country.of(timeZone: "Etc/UTC") == nil)
        #expect(Country.find("BV")?.timeZones.isEmpty == true)
    }

    @Test("Phone and postal patterns compile in ICU and match their own examples")
    func patternsMatchExamples() throws {
        let covered = Country.all.filter { $0.phone != nil }
        #expect(covered.map(\.alpha2) == ["CN", "DE", "GB", "JP", "US"])
        for country in covered {
            let phone = try #require(country.phone)
            #expect(try Self.wholeMatch(phone.mobilePattern, phone.mobileExample), "\(country.alpha2)")
            let postal = try #require(country.postal)
            for example in postal.examples {
                #expect(try Self.wholeMatch(postal.pattern, example), "\(country.alpha2) \(example)")
            }
        }
        #expect(Country.find("US")?.dateOrder == .mdy)
        #expect(Country.find("GB")?.phone?.mobileNationalForm == .withTrunkPrefix)
    }
}
