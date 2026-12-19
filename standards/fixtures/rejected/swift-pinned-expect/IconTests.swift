// Rejected fixture: a test pins how many icons a registry holds (custom rule
// no_pinned_collection_size).
import Testing

struct IconTests {
    @Test func icons() {
        let icons = ["install": "shippingbox"]
        #expect(icons.count == 55)
    }
}
