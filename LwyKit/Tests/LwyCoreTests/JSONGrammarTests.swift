import Foundation
import Testing
@testable import LwyCore

@Suite("Lossless JSON grammar")
struct JSONGrammarTests {
    @Test("Strict JSON rejects unknown escapes, literal controls, invalid Unicode escapes and leading zeroes")
    func invalidGrammar() {
        for source in [#""\q""#, "\"a\nb\"", "\"a\tb\"", "01", "-01", "[01]", #"{"a":"\uZZZZ"}"#,
                       #""\'""#, "\u{A0}true", "[1 2]", "1.", "1e", "+1"] {
            for autoFix in [false, true] {
                #expect(throws: UtilityJSONError.invalidJSON) {
                    try UtilityJSON.parse(source, deep: false, autoFix: autoFix)
                }
            }
        }
    }

    @Test("Empty keys and escaped surrogate pairs decode without losing Unicode content")
    func unicodeStrings() throws {
        let empty = try UtilityJSON.parse(#"{"":1}"#, deep: false, autoFix: false)
        #expect(empty.root.children.first?.label == "")
        #expect(empty.root.children.first?.value == "1")
        #expect(try UtilityJSON.parse(#""\ud83d\ude00""#, deep: false).root.value == "😀")
        #expect(try UtilityJSON.parse(#""\uD834\uDD1E""#, deep: false).root.value == "𝄞")
        #expect(try UtilityJSON.parse("\"a\u{301}\"", deep: false).root.value == "a\u{301}")
        #expect(try UtilityJSON.parse(#""\n\t\b\f\r\/\\\"""#, deep: false).root.value == "\n\t\u{8}\u{C}\r/\\\"")
        // Swift strings cannot represent isolated UTF-16 surrogates; reject instead of replacement/data loss.
        for source in [#""\uD800""#, #""\uDC00""#, #""\uD800\u0041""#] {
            #expect(throws: UtilityJSONError.invalidJSON) { try UtilityJSON.parse(source, deep: false) }
        }
    }

    @Test("Canonical-equivalent but byte-distinct object keys and their repair tags remain distinct")
    func distinctKeys() throws {
        let source = "{'e\u{301}':1,\"é\":2,\"\":3}"
        let result = try UtilityJSON.parse(source, deep: false)
        #expect(result.root.children.count == 3)
        #expect(result.root.children.map(\.value) == ["1", "2", "3"])
        #expect(Array(result.root.children[0].label.utf8) == [101, 204, 129])
        #expect(Array(result.root.children[1].label.utf8) == [195, 169])
        #expect(result.root.children[0].fixKinds == [.singleQuote])
        #expect(result.root.children[1].fixKinds.isEmpty)
        #expect(Array(result.source.utf8) == Array(source.utf8))
        let duplicate = try UtilityJSON.parse(#"{"x":1,"x":2}"#, deep: false)
        #expect(duplicate.root.children.count == 1)
        #expect(duplicate.root.children[0].value == "2")
        #expect(duplicate.source == #"{"x":1,"x":2}"#)
    }

    @Test("Strict, repaired and deeply encoded numbers preserve exact lexemes and warn about floating-point limits")
    func exactNumbers() throws {
        for number in ["9007199254740993", "0.123456789012345678901234567890123456789", "1e400", "1e-400"] {
            let strict = try UtilityJSON.parse(number, deep: false, autoFix: false)
            #expect(strict.root.value == number)
            #expect(strict.warnings == [.numberPrecision])
            let repaired = try UtilityJSON.parse("{a: \(number)}", deep: false, autoFix: true)
            #expect(repaired.root.children[0].value == number)
            #expect(repaired.warnings == [.numberPrecision])
            let wrapped = String(decoding: try JSONSerialization.data(withJSONObject: [number]), as: UTF8.self)
            let deep = try UtilityJSON.parse(wrapped, deep: true)
            #expect(deep.root.children[0].value == number)
            #expect(deep.warnings == [.numberPrecision])
        }
        #expect(try UtilityJSON.parse("-0", deep: false).root.value == "-0")
        #expect(try UtilityJSON.parse("1.2500e+0", deep: false).root.value == "1.2500e+0")
        #expect(try UtilityJSON.parse("{a:'9007199254740993'}", deep: false).warnings.isEmpty)
    }

    @Test("Parser bounds apply before recursive descent for both strict and repaired syntax")
    func bounds() throws {
        let deep = "{'\"':" + String(repeating: "[", count: 1000) + "0" + String(repeating: "]", count: 1000) + "}"
        #expect(throws: UtilityJSONError.depthLimit) { try UtilityJSON.parse(deep, deep: false) }
        let bracketText = "{a:'" + String(repeating: "[", count: 100) + "'}"
        #expect(try UtilityJSON.parse(bracketText, deep: false).root.children[0].value == String(repeating: "[", count: 100))
    }
}
