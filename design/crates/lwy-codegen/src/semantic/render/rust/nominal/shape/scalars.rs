use crate::semantic::{
    graph::*,
    render::rust::text::Text,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn source(
    r: &TypeEmissionRequest,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let json = r
        .graph
        .nodes
        .iter()
        .any(|n| matches!(n.shape, TypeShape::Scalar(ScalarKind::Json)));
    let decimal = json
        || r.graph
            .nodes
            .iter()
            .any(|n| matches!(n.shape, TypeShape::Scalar(ScalarKind::Decimal)));
    if decimal {
        out.push("let bigint = host!(store.big_integer_type(work));\nlet decimal = host!(store.decimal_type(work, &bigint));\n", k)?;
    }
    if json {
        out.push("let text = host!(store.text_type(work));\nlet jsons = host!(Jsons::open(work, store, &decimal, &text));\n", k)?;
    }
    for node in &r.graph.nodes {
        k.unit()?;
        let TypeShape::Scalar(scalar) = node.shape else {
            continue;
        };
        out.push("let v", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        out.push(" = ", k)?;
        if scalar == ScalarKind::Json {
            out.push("jsons.type_witness();\n", k)?;
            continue;
        }
        if scalar == ScalarKind::Decimal {
            out.push("decimal.clone();\n", k)?;
            continue;
        }
        out.push("host!(store.", k)?;
        out.push(
            match scalar {
                ScalarKind::Unit => "unit_type",
                ScalarKind::Never => "never_type",
                ScalarKind::Bool => "bool_type",
                ScalarKind::Int8 => "integer_type::<Int8>",
                ScalarKind::Int16 => "integer_type::<Int16>",
                ScalarKind::Int32 => "integer_type::<Int32>",
                ScalarKind::Int64 => "integer_type::<Int64>",
                ScalarKind::UInt8 => "integer_type::<UInt8>",
                ScalarKind::UInt16 => "integer_type::<UInt16>",
                ScalarKind::UInt32 => "integer_type::<UInt32>",
                ScalarKind::UInt64 => "integer_type::<UInt64>",
                ScalarKind::Float32 => "binary_type::<Binary32>",
                ScalarKind::Float64 => "binary_type::<Binary64>",
                ScalarKind::Scalar => "scalar_type",
                ScalarKind::String => "text_type",
                ScalarKind::Bytes => "bytes_type",
                ScalarKind::BigInt => "big_integer_type",
                ScalarKind::Duration => "duration_type",
                _ => return Err(E::HelperMismatch),
            },
            k,
        )?;
        out.push("(work));\n", k)?;
    }
    Ok(())
}
