import Foundation
@testable import LwyCore
import Testing

@Suite("Developer text tools")
struct DeveloperUtilitiesTests {
    @Test("Base64 preserves Unicode, NUL, BOM and wrapped input while rejecting malformed bytes")
    func base64() throws {
        for text in ["", "hello", "你好 👩🏽‍💻", "\u{FEFF}text\0\n", "e\u{301}"] {
            #expect(try UtilityBase64.decode(UtilityBase64.encode(text)) == text)
        }
        #expect(try UtilityBase64.decode(" aG Vs\r\nbG8=\t") == "hello")
        for source in ["YQ", "YQ=", "YR==", "YQ===", "YQ==!", "éééé", "YQ==YQ=="] {
            #expect(throws: UtilityInputError.invalidBase64) { try UtilityBase64.decode(source) }
        }
        #expect(throws: UtilityInputError.invalidUTF8) { try UtilityBase64.decode("/w==") }
    }

    @Test("Maximum Base64 payload round-trips without rejecting its encoded expansion")
    func base64Maximum() throws {
        let source = String(repeating: "x", count: UtilityInput.maximumBytes)
        let encoded = try UtilityBase64.encode(source)
        #expect(encoded.utf8.count == UtilityBase64.maximumEncodedBytes)
        #expect(try UtilityBase64.decode(encoded) == source)
        let oversized = Data(repeating: 120, count: UtilityInput.maximumBytes + 1).base64EncodedString()
        #expect(throws: UtilityInputError.inputTooLarge) { try UtilityBase64.decode(oversized) }
    }

    @Test("URL components follow RFC3986 and queries preserve duplicate and valueless parameters")
    func urls() throws {
        #expect(try UtilityURL.encodeComponent("!'()* +/你好") == "%21%27%28%29%2A%20%2B%2F%E4%BD%A0%E5%A5%BD")
        #expect(try UtilityURL.decodeComponent("a+b%20c%2B") == "a+b c+")
        for source in ["%", "%2", "%GG", "%FF", "%C0%80"] {
            #expect(throws: UtilityInputError.invalidPercentEncoding) { try UtilityURL.decodeComponent(source) }
        }
        let items = try UtilityURL.inspectQuery("https://example.test/p?a=1&a=2&flag&empty=&q=a+b&escaped=%2B&=x#ignored")
        #expect(items.map(\.name) == ["a", "a", "flag", "empty", "q", "escaped", ""])
        #expect(items.map(\.value) == ["1", "2", nil, "", "a b", "+", "x"])
        #expect(items.map(\.id) == Array(0 ..< 7))
        #expect(try UtilityURL.inspectQuery("https://example.test/path").isEmpty)
        #expect(try UtilityURL.inspectQuery("https://example.test/#?not-a-query").isEmpty)
        #expect(try UtilityURL.inspectQuery("q=what?")[0].value == "what?")
        #expect(try UtilityURL.inspectQuery("x= https://example.test")[0].value == " https://example.test")
        #expect(try UtilityURL.inspectQuery("https://example.test/a=b?q=1")[0].value == "1")
        #expect(try UtilityURL.inspectQuery("/relative/a=b?q=1")[0].name == "q")
        #expect(throws: UtilityInputError.tooManyQueryParameters) {
            try UtilityURL.inspectQuery(Array(repeating: "x=1", count: 1001).joined(separator: "&"))
        }
        #expect(try UtilityURL.inspectQuery("?x=%E4%BD%A0")[0].value == "你")
        #expect(throws: UtilityInputError.invalidPercentEncoding) { try UtilityURL.inspectQuery("x=%FF") }
    }

    @Test("All SHA variants match published abc vectors and empty/Unicode input remains exact")
    func hashes() throws {
        #expect(try UtilityHash.digest("abc", algorithm: .sha256) == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        #expect(try UtilityHash.digest("abc", algorithm: .sha384) == "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7")
        #expect(try UtilityHash.digest("abc", algorithm: .sha512) == "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f")
        #expect(try UtilityHash.digest("", algorithm: .sha256) == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        #expect(try UtilityHash.digest("你好", algorithm: .sha256) == "670d9743542cae3ea7ebe36af56bd53648b0a1126162e78d81a32934a711302e")
        #expect(try UtilityHash.digest("abc\n", algorithm: .sha256) != UtilityHash.digest("abc", algorithm: .sha256))
    }

    @Test("UUID generation is bounded and applies version/variant bits to caller-owned randomness")
    func uuids() throws {
        let zero = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000000"))
        let generated = try UtilityUUID.generate(count: 1000, using: { zero })
        #expect(generated.count == 1000)
        #expect(generated[0] == "00000000-0000-4000-8000-000000000000")
        #expect(generated.allSatisfy { UtilityUUID.inspect($0)?.isVersion4 == true })
        #expect(UtilityUUID.inspect("AABBCCDD-0000-4000-B000-000000000000")?.canonical == "aabbccdd-0000-4000-b000-000000000000")
        #expect(UtilityUUID.inspect("00000000-0000-1000-8000-000000000000")?.isVersion4 == false)
        #expect(UtilityUUID.inspect("00000000-0000-4000-0000-000000000000")?.isRFCVariant == false)
        #expect(UtilityUUID.inspect("aabbccdd00004000b000000000000000") == nil)
        #expect(UtilityUUID.inspect("not a uuid") == nil)
        for count in [0, -1, 1001] {
            #expect(throws: UtilityInputError.invalidBulkCount) { try UtilityUUID.generate(count: count, using: { zero }) }
        }
    }

    @Test("Unicode statistics count graphemes and preserve deliberate line semantics")
    func text() throws {
        let stats = try UtilityText.statistics("e\u{301} 👩🏽‍💻\r\n你好\n")
        #expect(stats.characters == 7)
        #expect(stats.scalars == 12)
        #expect(stats.words == 3)
        #expect(stats.lines == 2)
        #expect(stats.bytes == 28)
        #expect(try UtilityText.statistics("").lines == 0)
        #expect(try UtilityText.statistics("\n").lines == 1)
        #expect(try UtilityText.statistics("a\n\n").lines == 2)
        #expect(try UtilityText.transform("a\r\nb\ra\r\n", operation: .deduplicateLines) == "a\nb\n")
        #expect(try UtilityText.transform("a\n\na\n", operation: .deduplicateLines) == "a\n\n")
        #expect(try UtilityText.transform("A\na\nA", operation: .deduplicateLines) == "A\na")
        #expect(try UtilityText.transform("e\u{301}\né", operation: .deduplicateLines) == "e\u{301}\né")
        #expect(try UtilityText.transform("Straße", operation: .uppercase) == "STRASSE")
        #expect(try UtilityText.transform("HELLO 你好", operation: .lowercase) == "hello 你好")
    }

    @Test("UTF8 input bounds apply before every expensive operation")
    func admission() {
        let source = String(repeating: "你", count: 333_334)
        #expect(throws: UtilityInputError.inputTooLarge) { try UtilityBase64.encode(source) }
        #expect(throws: UtilityInputError.inputTooLarge) { try UtilityURL.encodeComponent(source) }
        #expect(throws: UtilityInputError.inputTooLarge) { try UtilityHash.digest(source, algorithm: .sha256) }
        #expect(throws: UtilityInputError.inputTooLarge) { try UtilityText.statistics(source) }
    }

    @Test("Cancelled computations stop before generating, hashing or parsing input")
    func cancellation() async {
        let task = Task {
            while !Task.isCancelled { await Task.yield() }
            #expect(throws: CancellationError.self) { try UtilityUUID.generate(count: 1, using: { UUID() }) }
            #expect(throws: CancellationError.self) { try UtilityHash.digest("abc", algorithm: .sha256) }
            #expect(throws: CancellationError.self) { try UtilityJSON.parse("{\"ok\":true}", deep: true) }
        }
        task.cancel()
        await task.value
    }
}
