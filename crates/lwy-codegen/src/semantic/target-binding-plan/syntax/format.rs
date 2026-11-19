//! Exact neutral projection of checked interpolation; no runtime template parser.
/// ASCII integer letter case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LetterCase {
    /// Lowercase digits.
    Lower,
    /// Uppercase digits.
    Upper,
}
/// Exact source formatting rounding mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatRounding {
    /// Truncate.
    TowardZero,
    /// Toward negative infinity.
    Floor,
    /// Toward positive infinity.
    Ceil,
    /// Ties to even.
    HalfEven,
    /// Ties away from zero.
    HalfAway,
}
/// Finite float formatting semantics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FloatFormat {
    /// Shortest round-trip.
    Shortest,
    /// Fixed fraction digits.
    Fixed {
        /// Requested digits.
        digits: u64,
        /// Exact rounding.
        rounding: FormatRounding,
    },
    /// Scientific notation.
    Scientific {
        /// Requested digits.
        digits: u64,
        /// Exact rounding.
        rounding: FormatRounding,
    },
}
/// Decimal presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecimalFormat {
    /// Plain notation.
    Plain,
    /// Scientific notation.
    Scientific,
}
/// Closed checked source format specification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatSpec {
    /// Default format for the checked type.
    Default,
    /// Text format.
    Text,
    /// Boolean format.
    Bool,
    /// Unit format.
    Unit,
    /// Duration format.
    Duration,
    /// Integer format.
    Integer {
        /// Admitted radix.
        radix: u32,
        /// Digit case.
        case: LetterCase,
    },
    /// Float format.
    Float(FloatFormat),
    /// Decimal format.
    Decimal(DecimalFormat),
}
/// Ordered decoded segment, retaining repeated holes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormatSegmentV1 {
    /// Decoded literal UTF-8.
    Literal(String),
    /// Already evaluated argument and its checked spec.
    Hole {
        /// Logical operand index.
        argument: u32,
        /// Complete checked spec.
        spec: FormatSpec,
    },
}
/// Semantic interpolation identity, excluding spans and scanning charges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatIdentityV1 {
    /// Ordered decoded literals and holes.
    pub segments: Vec<FormatSegmentV1>,
    /// All evaluated value operands, including unused ones.
    pub argument_count: u32,
    /// Sorted unique referenced operands.
    pub referenced_arguments: Vec<u32>,
}
