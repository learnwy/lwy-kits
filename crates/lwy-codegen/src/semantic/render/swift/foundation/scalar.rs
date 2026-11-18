//! Exact existing APP images; native String/Double/Int are never inferred.
use crate::semantic::graph::ScalarKind;

pub(in crate::semantic::render::swift) fn image(kind: ScalarKind) -> &'static str {
    match kind {
        ScalarKind::Bool => "LBool",
        ScalarKind::Unit => "LUnit",
        ScalarKind::Never => "LNever",
        ScalarKind::Int8 => "LInt8",
        ScalarKind::Int16 => "LInt16",
        ScalarKind::Int32 => "LInt32",
        ScalarKind::Int64 => "LInt64",
        ScalarKind::UInt8 => "LUInt8",
        ScalarKind::UInt16 => "LUInt16",
        ScalarKind::UInt32 => "LUInt32",
        ScalarKind::UInt64 => "LUInt64",
        ScalarKind::Float32 => "LFloat32",
        ScalarKind::Float64 => "LFloat64",
        ScalarKind::BigInt => "LBigInt",
        ScalarKind::Decimal => "LDecimal",
        ScalarKind::Scalar => "LScalar",
        ScalarKind::String => "LString",
        ScalarKind::Bytes => "LBytes",
        ScalarKind::Regex => "CoreRegex",
        ScalarKind::Duration => "LDuration",
        ScalarKind::Json => "LJson",
    }
}

pub(in crate::semantic::render::swift) fn fixed_integer(kind: ScalarKind) -> bool {
    matches!(
        kind,
        ScalarKind::Int8
            | ScalarKind::Int16
            | ScalarKind::Int32
            | ScalarKind::Int64
            | ScalarKind::UInt8
            | ScalarKind::UInt16
            | ScalarKind::UInt32
            | ScalarKind::UInt64
    )
}
