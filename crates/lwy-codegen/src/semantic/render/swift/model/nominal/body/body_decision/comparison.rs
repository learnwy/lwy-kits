//! Closed scalar witnesses supplied by LwyAppCore. No native operation is fabricated.
use super::*;

pub(super) fn emit(
    model: &Model<'_>,
    node: &Node<'_>,
    marks: &mut Marks,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let (eq, ord) = match node.shape {
        Shape::Scalar(
            ScalarKind::Bool
            | ScalarKind::Int8
            | ScalarKind::Int16
            | ScalarKind::Int32
            | ScalarKind::Int64
            | ScalarKind::UInt8
            | ScalarKind::UInt16
            | ScalarKind::UInt32
            | ScalarKind::UInt64
            | ScalarKind::String
            | ScalarKind::Bytes,
        ) => ("sourceEquality", Some("sourceOrdering")),
        Shape::Scalar(ScalarKind::Unit) => ("unitOrdering", Some("unitOrdering")),
        Shape::Tuple(fields) if fields.is_empty() => ("unitOrdering", Some("unitOrdering")),
        Shape::Scalar(ScalarKind::Scalar) => ("scalarOrdering", Some("scalarOrdering")),
        Shape::Scalar(ScalarKind::Duration) => ("durationOrdering", Some("durationOrdering")),
        Shape::Range(_) => ("rangeEquality", None),
        Shape::Scalar(
            ScalarKind::Float32 | ScalarKind::Float64 | ScalarKind::BigInt | ScalarKind::Decimal,
        ) => ("sourceNumericCompare", Some("sourceNumericCompare")),
        Shape::Scalar(ScalarKind::Json) => ("sourceJsonEqual", None),
        _ => return Ok(()),
    };
    for (name, result, helper, method) in [
        ("sourceEqual", "Bool", Some(eq), "equal"),
        ("sourceCompare", "Int", ord, "compare"),
    ] {
        let Some(helper) = helper else { continue };
        let start = out.position();
        head(node.id, name, out, k)?;
        let context = matches!(helper, "sourceNumericCompare" | "sourceJsonEqual");
        out.push(
            if context {
                "(_ frame: borrowing CallContextV1, _ left: "
            } else {
                "(_ _: borrowing CallContextV1, _ left: "
            },
            k,
        )?;
        item(node.id, out, k)?;
        out.push(", _ right: ", k)?;
        item(node.id, out, k)?;
        out.push(") throws -> ", k)?;
        out.push(result, k)?;
        out.push(" { try ", k)?;
        if context {
            out.push("frame.", k)?;
            out.push(helper, k)?;
            out.push("(left, right)", k)?;
            if helper == "sourceNumericCompare" && method == "equal" {
                out.push(" == 0", k)?;
            }
            out.push(" }\n", k)?;
            marks.glue(node.origin, start, out, k)?;
            continue;
        }
        if helper.starts_with("source") {
            representation::value(model, node.id, representation::Position::Item, out, k)?;
            out.push(".", k)?;
            out.push(helper, k)?;
            out.push("(collections)", k)?;
        } else {
            out.push("collections.", k)?;
            out.push(helper, k)?;
            if helper == "rangeEquality" {
                out.push("(of: ", k)?;
                representation::value(model, node.id, representation::Position::Item, out, k)?;
                out.push(".self)", k)?;
            } else {
                out.push("()", k)?;
                if method == "equal" {
                    out.push(".equality", k)?;
                }
            }
        }
        out.push(".", k)?;
        out.push(method, k)?;
        out.push("(left, right) }\n", k)?;
        marks.glue(node.origin, start, out, k)?;
    }
    Ok(())
}
