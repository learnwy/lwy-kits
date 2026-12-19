//! Consumer-owned translations use only concrete public APP factory/projection ports.
use super::*;

pub(in crate::semantic::render::swift::model::nominal) fn borrowed(
    model: &Model<'_>,
    field: &Field<'_>,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    Ok(field.optional
        || matches!(
            model.get(model.resolve(field.ty, k)?, k)?.shape,
            Shape::Callable(_)
                | Shape::Option(_)
                | Shape::Nullable(_)
                | Shape::Presence(_)
                | Shape::Result { .. }
                | Shape::Outcome { .. }
        ))
}

pub(in crate::semantic::render::swift::model::nominal) fn validate_pack(
    model: &Model<'_>,
    field: &Field<'_>,
    variable: &str,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if !field.optional
        && model
            .get(model.resolve(field.ty, k)?, k)?
            .shape
            .identity()
            .is_some()
    {
        out.push("        try ", k)?;
        token("d", model.resolve(field.ty, k)?, out, k)?;
        out.push(".witness.validate(", k)?;
        out.push(variable, k)?;
        out.push(".root)\n", k)?;
    }
    Ok(())
}

pub(in crate::semantic::render::swift::model::nominal) fn value_type(
    model: &Model<'_>,
    field: &Field<'_>,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if field.optional {
        out.push("CoreItem<", k)?;
        members::field_type(model, field, out, k)?;
        out.push(">", k)
    } else {
        representation::value(
            model,
            model.resolve(field.ty, k)?,
            representation::Position::StoredMember,
            out,
            k,
        )
    }
}
pub(in crate::semantic::render::swift::model::nominal) fn expression(
    model: &Model<'_>,
    field: &Field<'_>,
    variable: &str,
    pack: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if field.optional {
        out.push(variable, k)?;
        return if pack {
            Ok(())
        } else {
            out.push(".clone()", k)
        };
    }
    let shape = model.get(model.resolve(field.ty, k)?, k)?.shape;
    if shape.identity().is_some() {
        if pack {
            out.push(variable, k)?;
            return out.push(".value()", k);
        }
        token("adopt", model.resolve(field.ty, k)?, out, k)?;
        out.push("(", k)?;
        out.push(variable, k)?;
        return out.push(")", k);
    }
    let port = match shape {
        Shape::Scalar(kind) => match (kind, pack) {
            (ScalarKind::Unit, _) => {
                if pack {
                    "unit"
                } else {
                    ""
                }
            }
            (ScalarKind::Bool, true) => "boolean",
            (ScalarKind::Bool, false) => "booleanValue",
            (
                ScalarKind::Int8
                | ScalarKind::Int16
                | ScalarKind::Int32
                | ScalarKind::Int64
                | ScalarKind::UInt8
                | ScalarKind::UInt16
                | ScalarKind::UInt32,
                true,
            ) => "integer",
            (
                ScalarKind::Int8
                | ScalarKind::Int16
                | ScalarKind::Int32
                | ScalarKind::Int64
                | ScalarKind::UInt8
                | ScalarKind::UInt16
                | ScalarKind::UInt32,
                false,
            ) => "integerValue",
            (ScalarKind::UInt64, true) => "index",
            (ScalarKind::UInt64, false) => "indexValue",
            (
                ScalarKind::Float32
                | ScalarKind::Float64
                | ScalarKind::BigInt
                | ScalarKind::Decimal,
                true,
            ) => "number",
            (ScalarKind::Float32, false) => "float32Value",
            (ScalarKind::Float64, false) => "float64Value",
            (ScalarKind::BigInt, false) => "bigIntValue",
            (ScalarKind::Decimal, false) => "decimalValue",
            (ScalarKind::Scalar, true) => "scalar",
            (ScalarKind::Scalar, false) => "scalarValue",
            (ScalarKind::String, true) => "string",
            (ScalarKind::String, false) => "stringValue",
            (ScalarKind::Bytes, true) => "byteValue",
            (ScalarKind::Bytes, false) => "bytesValue",
            (ScalarKind::Duration, true) => "duration",
            (ScalarKind::Duration, false) => "durationValue",
            (ScalarKind::Json, true) => "json",
            (ScalarKind::Json, false) => "jsonValue",
            _ => return Err(E::ProjectionMismatch),
        },
        Shape::Tuple(ids) if ids.is_empty() => {
            if pack {
                "unit"
            } else {
                ""
            }
        }
        Shape::Tuple(ids) if ids.len() != 2 => {
            if pack {
                out.push(variable, k)?;
                return out.push(".value()", k);
            }
            token("adoptProduct", model.resolve(field.ty, k)?, out, k)?;
            out.push("(", k)?;
            out.push(variable, k)?;
            return out.push(")", k);
        }
        Shape::Tuple(_) if pack => {
            out.push("collections.pairValue(", k)?;
            out.push(variable, k)?;
            return out.push(")", k);
        }
        Shape::Tuple(_) => "pairProjection",
        Shape::Range(_) => {
            if pack {
                "range"
            } else {
                "rangeValue"
            }
        }
        Shape::List(_) => {
            if pack {
                "listValue"
            } else {
                "listProjection"
            }
        }
        Shape::Array { .. } => {
            if pack {
                out.push(variable, k)?;
                return out.push(".boxed(using: collections)", k);
            }
            crate::semantic::render::swift::model::array::value_name(
                model.resolve(field.ty, k)?,
                out,
                k,
            )?;
            out.push(".adopt(", k)?;
            out.push(variable, k)?;
            return out.push(", using: collections)", k);
        }
        Shape::Callable(_)
        | Shape::Option(_)
        | Shape::Nullable(_)
        | Shape::Presence(_)
        | Shape::Result { .. }
        | Shape::Outcome { .. } => {
            out.push(variable, k)?;
            return if pack {
                Ok(())
            } else {
                out.push(".clone()", k)
            };
        }
        _ => return Err(E::ProjectionMismatch),
    };
    if port.is_empty() {
        return out.push("LUnit()", k);
    }
    out.push("collections.", k)?;
    out.push(port, k)?;
    out.push("(", k)?;
    if port != "unit" {
        out.push(variable, k)?;
    }
    if !pack && matches!(shape, Shape::Scalar(ScalarKind::Json)) {
        out.push(", using: json", k)?;
    }
    out.push(")", k)
}
