//! Structural storage declarations. Factory setup supplies each concrete child witness.
use super::{factory_array, source, sum};
use crate::semantic::render::kotlin::emission::ranges::protocols;
use crate::semantic::render::kotlin::{shape, text};
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::TargetPackagePlanV1,
};

pub(in crate::semantic::render::kotlin::emission) fn supports(shape: &TypeShape) -> bool {
    matches!(
        shape,
        TypeShape::Array { .. }
            | TypeShape::List(_)
            | TypeShape::Map { .. }
            | TypeShape::Set(_)
            | TypeShape::Option(_)
            | TypeShape::Presence(_)
            | TypeShape::Nullable(_)
            | TypeShape::Result { .. }
            | TypeShape::Outcome { .. }
    )
}

pub(in crate::semantic::render::kotlin::emission) fn generate(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    plan: &TargetPackagePlanV1,
    path: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<
    (
        Vec<u8>,
        source::Spans,
        Vec<crate::semantic::render::kotlin::emission_ir::Declaration>,
    ),
    E,
> {
    let mut spans: source::Spans = Default::default();
    let mut cases = Vec::new();
    let bytes = text::encode(k, |out, k| {
        out.push("package ", k)?;
        out.push(&plan.package.public_entry, k)?;
        out.push(
            "\n\nimport learnwy.app.values.*\nimport learnwy.app.values.execution.*\n\n",
            k,
        )?;
        let start = out.position();
        if let TypeShape::Array { element, length } = node.shape {
            factory_array::declaration(out, node.id, element, length, k)?;
        } else {
            let aggregate = shape::aggregate(&node.shape).ok_or(E::GraphInvalid)?;
            out.push("public typealias ", k)?;
            shape::ty(out, node.id, k)?;
            out.push(" = ", k)?;
            out.push(aggregate.owner, k)?;
            out.push("<", k)?;
            for (index, child) in aggregate.children.into_iter().flatten().enumerate() {
                k.unit()?;
                if index != 0 {
                    out.push(", ", k)?;
                }
                shape::ty(out, child, k)?;
            }
            out.push(">\n", k)?;
        }
        spans[0] = Some(ByteRange {
            start,
            end: out.position(),
        });
        let start = out.position();
        out.push("public fun ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("_clone(value: ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("): Call<", k)?;
        shape::ty(out, node.id, k)?;
        out.push("> = value.clone()\n", k)?;
        spans[1] = Some(ByteRange {
            start,
            end: out.position(),
        });
        let start = out.position();
        out.push("public fun ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("_release(value: ", k)?;
        shape::ty(out, node.id, k)?;
        out.push("): Verdict<LUnit, Misuse> = when (val result = value.release()) {\n    is Verdict.Err -> result\n    is Verdict.Ok -> Verdict.Ok(LUnit)\n}\n",k)?;
        spans[2] = Some(ByteRange {
            start,
            end: out.position(),
        });
        cases = sum::source(out, node, &request.graph.nodes, path, plan, k)?;
        super::list_make::source(out, node, path, plan, &mut cases, k)?;
        super::array_make::source(out, node, &request.graph.nodes, path, plan, &mut cases, k)?;
        let mut nullable = false;
        for (index, protocol) in protocols::selected(&request.graph.nodes, node, k)?
            .into_iter()
            .enumerate()
        {
            if let Some(protocol) = protocol {
                let start = out.position();
                nullable |= protocols::source(out, &request.graph.nodes, node, protocol, k)?;
                spans[12 + index] = Some(ByteRange {
                    start,
                    end: out.position(),
                });
            }
        }
        if nullable {
            out.push(
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/src/semantic/render/kotlin/emission/nullable-witness.kt.in"
                )),
                k,
            )?;
        }
        Ok(())
    })?;
    let content = k.digest(&bytes).map_err(|_| E::Limit)?;
    k.admit_items(cases.len() as u64)?;
    let mut declarations = Vec::new();
    declarations
        .try_reserve_exact(cases.len())
        .map_err(|_| E::Limit)?;
    for case in cases {
        k.unit()?;
        declarations.push(crate::semantic::render::kotlin::emission_ir::Declaration {
            operation: case.operation,
            span: case.span,
            artifact: k.copy(&content)?,
            context: case.context,
            witnesses: case.witnesses,
            result: case.result,
            construction: case.construction,
            invocation: None,
        });
    }
    Ok((bytes, spans, declarations))
}
