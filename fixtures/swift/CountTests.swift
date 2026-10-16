import Testing

struct CountTests {
    @Test func countTheTestBuilt() {
        let lines = ["a", "b", "c"]
        #expect(lines.count == 3)
        #expect(Set(lines).count == lines.count)
    }

    @Test func countThatIsTheBehavior() {
        let digest = String(repeating: "0", count: 64)
        // A SHA-256 digest is 32 bytes, 64 hex characters.
        // swiftlint:disable:next no_pinned_collection_size
        #expect(digest.count == 64)
    }
}
