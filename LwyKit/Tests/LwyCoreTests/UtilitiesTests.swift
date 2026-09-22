import Foundation
import Testing
@testable import LwyCore

@Suite("Offline utilities")
struct UtilitiesTests {
    @Test("CSS colors recognize supported formats and preserve opacity")
    func colors() throws {
        #expect(UtilityColor.parse("#abc")?.hex == "#AABBCC")
        #expect(UtilityColor.parse("#abcd")?.hex == "#AABBCCDD")
        #expect(UtilityColor.parse("rgba(100%, 0%, 50%, 25%)")?.hex == "#FF008040")
        #expect(UtilityColor.parse("rgb(255 0 0 / .5)")?.hex == "#FF000080")
        #expect(UtilityColor.parse("RGB(\n255 0 0\n/ 50%)")?.hex == "#FF000080")
        for hue in ["180", "-180deg", "0.5turn", "200grad", "3.141592653589793rad", "540deg"] {
            #expect(UtilityColor.parse("hsl(\(hue) 100% 50%)")?.hex == "#00FFFF")
        }
        let translucent = try #require(UtilityColor.parse("#12345678"))
        let reparsed = try #require(UtilityColor.parse(translucent.rgba))
        #expect(abs(reparsed.alpha - translucent.alpha) < 0.00000001)
        #expect(reparsed.hex == translucent.hex)
        #expect(UtilityColor.parse(translucent.hsla)?.hex == translucent.hex)
        #expect(UtilityColor.parse("#000")?.rgba == "rgba(0, 0, 0, 1)")
    }

    @Test("Invalid color syntax and out-of-range channels are rejected")
    func invalidColors() {
        for input in ["#ab", "#ggg", "red", "rgb(256 0 0)", "rgb(-1 0 0)", "rgb(1 2 3 / 101%)",
                      "rgb(1, 2, 3 / .5)", "rgb(1 2 3 4)", "hsl(0 1 50%)", "hsl(0 101% 50%)",
                      "rgb(NaN 0 0)", "rgb(1 2 3 /)", "rgb(1 2 3 / 0 / 1)", "#１２３"] {
            #expect(UtilityColor.parse(input) == nil, "Accepted \(input)")
        }
    }

    @Test("Boundary colors keep finite HSL and copied RGBA byte rounding")
    func colorPrecision() throws {
        for source in ["rgb(0.00000000000001 0 0)", "rgb(255 255 254.99999999999997)",
                       "rgb(1.5 2.5 3.5)", "rgba(0,0,0,0.00196078431372549)"] {
            let color = try #require(UtilityColor.parse(source))
            #expect(!color.hsla.lowercased().contains("inf"))
            #expect(!color.hsla.lowercased().contains("nan"))
            #expect(UtilityColor.parse(color.rgba)?.hex == color.hex)
            #expect(UtilityColor.parse(color.hsla)?.hex == color.hex)
        }
        for red in [0.5, 1.5, 63.5, 127.5, 191.5, 254.5] {
            for green in [0.5, 1.5, 63.5, 127.5, 191.5, 254.5] {
                for blue in [0.5, 1.5, 63.5, 127.5, 191.5, 254.5] {
                    let color = try #require(UtilityColor.parse("rgb(\(red) \(green) \(blue))"))
                    #expect(UtilityColor.parse(color.hsla)?.hex == color.hex)
                }
            }
        }
    }

    @Test("Deep JSON counts successful extra decodes at each node, including scalars")
    func deepJSON() throws {
        let source = #"{"payload":"{\"items\":[\"{\\\"enabled\\\":\\\"true\\\"}\",\"42\",\"null\",\"ordinary text\"]}","wrapped":"\"[1,2]\""}"#
        let normal = try UtilityJSON.parse(source, deep: false)
        #expect(normal.parseCount == 0)
        #expect(normal.root.children[0].kind == .string)
        let deep = try UtilityJSON.parse(source, deep: true)
        let payload = try #require(deep.root.children.first { $0.label == "payload" })
        #expect(payload.kind == .object)
        #expect(payload.parseCount == 1)
        #expect(payload.originalString?.hasPrefix("{\"items\"") == true)
        let items = try #require(payload.children.first).children
        #expect(items[0].kind == .object)
        #expect(items[0].parseCount == 1)
        #expect(items[0].children[0].kind == .boolean)
        #expect(items[0].children[0].parseCount == 1)
        #expect(items[1].kind == .number)
        #expect(items[2].kind == .null)
        #expect(items[3].kind == .string)
        #expect(items[3].parseCount == 0)
        let wrapped = try #require(deep.root.children.first { $0.label == "wrapped" })
        #expect(wrapped.kind == .array)
        #expect(wrapped.parseCount == 2)
        #expect(deep.parseCount == 7)
        #expect(try UtilityJSON.parse("true", deep: true).root.kind == .boolean)
        #expect(try UtilityJSON.parse("null", deep: true).root.kind == .null)
    }

    @Test("JSON budgets reject oversized trees and report a decode-budget remainder")
    func jsonBudgets() throws {
        #expect(throws: UtilityJSONError.inputTooLarge) {
            try UtilityJSON.parse("\"" + String(repeating: "x", count: 1_000_000) + "\"", deep: false)
        }
        let tooDeep = String(repeating: "[", count: 65) + "0" + String(repeating: "]", count: 65)
        #expect(throws: UtilityJSONError.depthLimit) { try UtilityJSON.parse(tooDeep, deep: false) }
        let tooWide = "[" + Array(repeating: "0", count: 10_000).joined(separator: ",") + "]"
        #expect(throws: UtilityJSONError.nodeLimit) { try UtilityJSON.parse(tooWide, deep: false) }
        #expect(throws: UtilityJSONError.invalidJSON) { try UtilityJSON.parse("{\"a\":}", deep: true) }
        let values = Array(repeating: "\"true\"", count: 5001)
        let data = try JSONSerialization.data(withJSONObject: values)
        let result = try UtilityJSON.parse(String(decoding: data, as: UTF8.self), deep: true)
        #expect(result.parseCount == 10_000)
        #expect(result.warnings == [.decodeLimit])
        #expect(result.root.children.last?.kind == .string)
        #expect(result.root.children.last?.value == "\"true\"")
    }

    @Test("Numbers that exceed the JSON parser precision carry an explicit warning")
    func jsonNumberPrecision() throws {
        let source = "0.1234567890123456789012345678901234567890123456789"
        let number = try UtilityJSON.parse(source, deep: false)
        #expect(number.warnings.contains(.numberPrecision))
        let wrapped = String(decoding: try JSONSerialization.data(withJSONObject: [source]), as: UTF8.self)
        #expect(try UtilityJSON.parse(wrapped, deep: true).warnings.contains(.numberPrecision))
        #expect(try UtilityJSON.parse("{\"x\":1.25,\"text\":\"12345678901234567890\"}", deep: false).warnings.isEmpty)
    }

    @Test("RGBA/HSLA display rounds to 2 dp while the exact string stays available")
    func colorDisplayPrecision() throws {
        let color = try #require(UtilityColor.parse("rgb(12.345678 24.25 36.125 / .12345678)"))
        #expect(color.rgbaDisplay == "rgba(12.35, 24.25, 36.13, 0.12)")
        #expect(color.rgba == "rgba(12.345678, 24.25, 36.125, 0.12345678)")
        #expect(color.rgbaRounded)
        #expect(color.hslaRounded)
        let plain = try #require(UtilityColor.parse("#2563eb"))
        #expect(plain.rgbaRounded == false)
        #expect(plain.rgbaDisplay == "rgba(37, 99, 235, 1)")
    }

    @Test("JSON auto-fix repairs the nested unquoted example and tags nodes")
    func jsonAutoFixNested() throws {
        let result = try UtilityJSON.parse("{a: \u{201C}{c: 1}\u{201D}}", deep: true, autoFix: true)
        #expect(result.repaired)
        let a = try #require(result.root.children.first)
        #expect(a.label == "a")
        #expect(a.kind == .object)
        #expect(a.fixed == true)
        #expect(a.fixCount == 2)
        #expect(a.fixKinds == [.unquotedKey, .smartQuote])
        #expect(a.parseCount == 1)
        let c = try #require(a.children.first)
        #expect(c.label == "c")
        #expect(c.fixed == true)
        #expect(c.fixKinds == [.unquotedKey])
        #expect(result.repairs.first { $0.kind == .unquotedKey }?.count == 2)
    }

    @Test("JSON auto-fix covers quotes, trailing commas, and Python literals")
    func jsonAutoFixKinds() throws {
        let object = try UtilityJSON.parse("{'x': 1, 'y': [1, 2,],}", deep: false, autoFix: true)
        #expect(object.root.fixed == true)
        #expect(object.root.fixKinds == [.trailingComma])
        #expect(object.root.children[0].fixKinds == [.singleQuote])
        #expect(object.root.children[1].fixKinds == [.singleQuote, .trailingComma])
        let literals = try UtilityJSON.parse("[True, False, None]", deep: false, autoFix: true)
        #expect(literals.root.children.allSatisfy { $0.fixed == true && $0.fixKinds.contains(.pythonLiteral) })
        // Without the flag parsing stays strict, and unrepairable input still fails.
        #expect(throws: UtilityJSONError.invalidJSON) { try UtilityJSON.parse("{a: 1}", deep: false, autoFix: false) }
    }

    @Test("JSON auto-fix inserts missing commas between object members")
    func jsonAutoFixMissingComma() throws {
        let object = try UtilityJSON.parse(#"{"a":1 "b":2}"#, deep: false, autoFix: true)
        #expect(object.root.fixKinds == [.missingComma])
        #expect(object.root.children.map(\.label) == ["a", "b"])
        // Whitespace-separated bare array values stay invalid even with repair.
        #expect(throws: UtilityJSONError.invalidJSON) { try UtilityJSON.parse("[1 2 3]", deep: false, autoFix: true) }
    }

    @Test("JSON auto-fix recovers a key quote placed after the colon")
    func jsonAutoFixMisplacedQuote() throws {
        let document = "{\n  \"event\": \"page.ready\",\n  \"status: \"200\"\n}"
        let result = try UtilityJSON.parse(document, deep: false, autoFix: true)
        let status = try #require(result.root.children.first { $0.label == "status" })
        #expect(status.kind == .string)
        #expect(status.value == "200")
        #expect(status.fixKinds == [.misplacedQuote])
        #expect(status.fixCount == 1)
        #expect(result.root.children.first { $0.label == "event" }?.fixed == nil)
        // Two-quote form with a numeric value.
        let numeric = try UtilityJSON.parse(#"{"status: 200"}"#, deep: false, autoFix: true)
        let repaired = try #require(numeric.root.children.first)
        #expect(repaired.kind == .number)
        #expect(repaired.fixKinds == [.misplacedQuote])
        // A valid colon inside a key is untouched.
        let valid = try UtilityJSON.parse(#"{"a:b": 1, "c:d": "x:y"}"#, deep: false, autoFix: true)
        #expect(valid.repaired == false)
        // Recovery reaches malformed inner encoded strings too.
        let inner = try UtilityJSON.parse(#"{"outer":"{\"b: 1}"}"#, deep: true, autoFix: true)
        let outer = try #require(inner.root.children.first)
        #expect(outer.kind == .object)
        #expect(outer.children.first?.fixKinds == [.misplacedQuote])
    }

    @Test("JSON auto-fix reaches a repaired inner encoded string")
    func jsonAutoFixInner() throws {
        let source = #"{"a":"{\"b\":1,}"}"#
        let result = try UtilityJSON.parse(source, deep: true, autoFix: true)
        #expect(result.repaired == false)
        let a = try #require(result.root.children.first)
        #expect(a.kind == .object)
        #expect(a.fixed == true)
        #expect(a.fixKinds == [.trailingComma])
        #expect(a.children.first?.fixed == nil)
    }

    @Test("Date grammar normalizes UTC, offsets, units and negative fractions")
    func dates() throws {
        #expect(UtilityDate.parse("1970-01-01", as: .iso)?.milliseconds == 0)
        #expect(UtilityDate.parse("1970-01-01T08:00:00+08:00", as: .iso)?.milliseconds == 0)
        #expect(UtilityDate.parse("1970-01-01T00:00", as: .iso)?.milliseconds == 0)
        #expect(UtilityDate.parse("2024-02-29T01:02:03.4Z", as: .iso)?.utc == "2024-02-29T01:02:03.400Z")
        #expect(UtilityDate.parse("-0.001", as: .seconds)?.utc == "1969-12-31T23:59:59.999Z")
        #expect(UtilityDate.parse("-1", as: .milliseconds)?.seconds == "-0.001")
        #expect(UtilityDate.parse("123.456", as: .seconds)?.milliseconds == 123456)
        #expect(UtilityDate.parse("0001-01-01", as: .iso)?.milliseconds == -62_135_596_800_000)
        #expect(UtilityDate.parse("0001-01-01", as: .iso)?.utc == "0001-01-01T00:00:00.000Z")
        #expect(UtilityDate.parse("1582-10-10", as: .iso)?.utc == "1582-10-10T00:00:00.000Z")
        #expect(UtilityDate.parse("253402300799999", as: .milliseconds)?.utc == "9999-12-31T23:59:59.999Z")
        let now = try #require(UtilityDate.now(Date(timeIntervalSince1970: 1.2349)))
        #expect(now.milliseconds == 1234)
        let parsed = try #require(UtilityDate.parse("0", as: .seconds))
        #expect(parsed.local(timeZone: TimeZone(secondsFromGMT: 0)!, locale: Locale(identifier: "en_US")).contains("1970"))
    }

    @Test("Impossible dates and ambiguous timestamp precision are rejected")
    func invalidDates() {
        for input in ["2023-02-29", "2024-04-31", "0000-01-01", "2024-13-01", "2024-01-00",
                      "2024-01-01T24:00Z", "2024-01-01T12:60Z", "2024-01-01T12:00:60Z",
                      "2024-01-01T12:00:00.0001Z", "2024-01-01T12:00+24:00", "2024-01-01T12:00+01:60",
                      "2024-01-01 12:00", "2024-01-01Z", "1500-02-29",
                      "2024-01-01T١٢:٣٤:٥٦Z", "2024-01-01T12:34:56.٧٨٩Z"] {
            #expect(UtilityDate.parse(input, as: .iso) == nil, "Accepted \(input)")
        }
        for input in ["1e3", "NaN", "Infinity", "1.0001", "253402300800", "-62135596800.001"] {
            #expect(UtilityDate.parse(input, as: .seconds) == nil)
        }
        #expect(UtilityDate.parse("1.5", as: .milliseconds) == nil)
    }
}
