import Foundation

/// A lossless inspection value: numbers keep their lexemes and object keys never use
/// Swift's canonically-equivalent String equality. Duplicate exact keys use the last value.
indirect enum UtilityJSONValue {
    case object([UtilityJSONProperty])
    case array([UtilityJSONValue])
    case string(String)
    case number(String)
    case boolean(Bool)
    case null
}

struct UtilityJSONProperty {
    let key: String
    let value: UtilityJSONValue
}

struct UtilityJSONParseResult {
    let value: UtilityJSONValue
    let fixes: [UtilityJSONFix]
    let numberPrecisionLimited: Bool
}
