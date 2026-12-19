// Rejected fixture: a test pins how many entries a growing catalog holds (custom rule
// no_pinned_collection_size).
import XCTest

final class CatalogTests: XCTestCase {
    func testCountries() {
        let countries = ["AD", "AE"]
        XCTAssertEqual(countries.count, 249)
    }
}
