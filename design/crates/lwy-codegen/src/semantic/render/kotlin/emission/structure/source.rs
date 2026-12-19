mod array;

use crate::semantic::render::kotlin::emission::ranges::{
    family::{Body, Operation},
    nested_range, protocols,
};
use crate::semantic::render::kotlin::{
    shape,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::TargetPackagePlanV1,
};

pub(in crate::semantic::render::kotlin::emission) type Spans = [Option<ByteRange>; 14];

pub(in crate::semantic::render::kotlin::emission) fn generate(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    plan: &TargetPackagePlanV1,
    operations: &[Option<Operation>; 6],
    nested: Option<nested_range::Plan>,
    debug_result: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<(Vec<u8>, Spans), E> {
    let mut spans: Spans = Default::default();
    let bytes = text::encode(k, |out, k| {
        out.push("package ", k)?;
        out.push(&plan.package.public_entry, k)?;
        out.push("\n\nimport learnwy.app.values.*\nimport learnwy.app.values.execution.Call\nimport learnwy.app.values.execution.Misuse\nimport learnwy.app.values.execution.Verdict\n\n", k)?;
        let aggregate = shape::aggregate(&node.shape);
        let array = match node.shape {
            TypeShape::Array { element, length } => Some((element, length)),
            _ => None,
        };
        let start = out.position();
        if let Some(nested) = nested {
            nested_range::declaration(out, &request.graph.nodes, node.id, nested, k)?;
        } else if let Some((element, length)) = array {
            array::declaration(out, node.id, element, length, k)?;
        } else {
            out.push("public typealias ", k)?;
            shape::ty(out, node.id, k)?;
            out.push(" = ", k)?;
            if debug_result {
                out.push(
                    "LOwnedResult<LString, learnwy.app.values.execution.SizeError>",
                    k,
                )?;
            } else if let Some(aggregate) = aggregate {
                out.push(aggregate.owner, k)?;
                out.push("<", k)?;
                for (index, child) in aggregate.children.into_iter().flatten().enumerate() {
                    if index > 0 {
                        out.push(", ", k)?;
                    }
                    shape::ty(out, child, k)?;
                }
                out.push(">", k)?;
            } else if let TypeShape::Scalar(kind) = node.shape {
                out.push(shape::scalar(kind).ok_or(E::GraphInvalid)?.target, k)?;
            } else {
                return Err(E::GraphInvalid);
            }
            out.push("\n", k)?;
        }
        spans[0] = Some(span(start, out));
        if shape::owned(&node.shape) {
            let start = out.position();
            signature(out, node.id, "_clone", k)?;
            out.push("value: ", k)?;
            shape::ty(out, node.id, k)?;
            out.push("): Call<", k)?;
            shape::ty(out, node.id, k)?;
            out.push("> = value.clone()\n", k)?;
            spans[1] = Some(span(start, out));

            let start = out.position();
            signature(out, node.id, "_release", k)?;
            out.push("value: ", k)?;
            shape::ty(out, node.id, k)?;
            out.push("): Verdict<LUnit, Misuse> = when (val result = value.release()) {\n    is Verdict.Ok -> Verdict.Ok(LUnit)\n    is Verdict.Err -> result\n}\n", k)?;
            spans[2] = Some(span(start, out));
        }
        let children = aggregate.map_or([array.map(|(element, _)| element), None], |a| a.children);
        let mut nullable = false;
        for (index, child) in children.into_iter().flatten().enumerate() {
            if nested.is_some() || debug_result {
                break;
            }
            let start = out.position();
            out.push("private fun ", k)?;
            element_name(out, node.id, index, k)?;
            out.push("(): ValueWitness<", k)?;
            shape::ty(out, child, k)?;
            out.push("> = ", k)?;
            nullable |= shape::witness(out, &request.graph.nodes, child, k)?;
            out.push("\n", k)?;
            spans[3 + index] = Some(span(start, out));
        }
        if nested.is_none() && !debug_result {
            for (index, protocol) in protocols::selected(&request.graph.nodes, node, k)?
                .into_iter()
                .enumerate()
            {
                if let Some(protocol) = protocol {
                    let start = out.position();
                    nullable |= protocols::source(out, &request.graph.nodes, node, protocol, k)?;
                    spans[12 + index] = Some(span(start, out));
                }
            }
        }
        if nullable {
            let start = out.position();
            out.push(
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/src/semantic/render/kotlin/emission/nullable-witness.kt.in"
                )),
                k,
            )?;
            spans[5] = Some(span(start, out));
        }
        for (index, operation) in operations.iter().flatten().enumerate() {
            let start = out.position();
            render_operation(
                out,
                node.id,
                *operation,
                children.iter().flatten().count(),
                nested.is_some(),
                k,
            )?;
            spans[6 + index] = Some(span(start, out));
        }
        Ok(())
    })?;
    Ok((bytes, spans))
}

fn span(start: u64, out: &Text) -> ByteRange {
    ByteRange {
        start,
        end: out.position(),
    }
}

fn signature(out: &mut Text, id: TypeId, suffix: &str, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("public fun ", k)?;
    shape::ty(out, id, k)?;
    out.push(suffix, k)?;
    out.push("(", k)
}

fn element_name(out: &mut Text, id: TypeId, index: usize, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    shape::ty(out, id, k)?;
    out.push("_element", k)?;
    out.unsigned(index as u64, k)
}

fn element(out: &mut Text, id: TypeId, index: usize, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    element_name(out, id, index, k)?;
    out.push("()", k)
}

fn arg(out: &mut Text, index: usize, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("p", k)?;
    out.unsigned(index as u64, k)
}

fn render_operation(
    out: &mut Text,
    id: TypeId,
    op: Operation,
    witnesses: usize,
    nested: bool,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    signature(out, id, op.suffix, k)?;
    let context = crate::semantic::render::kotlin::emission::ranges::ir::context(op);
    out.push(
        match context {
            crate::semantic::render::kotlin::emission_ir::KotlinContextV1::None => "",
            crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Store => {
                "store: ValueStore"
            }
            crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Work => "work: Work",
            crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Collections => {
                "construction: CollectionConstruction"
            }
        },
        k,
    )?;
    for (index, ty) in op.args.types().enumerate() {
        if op.store || index > 0 {
            out.push(", ", k)?;
        }
        if matches!(op.body, Body::Sum { .. }) {
            out.push("value", k)?;
        } else {
            arg(out, index, k)?;
        }
        out.push(": ", k)?;
        shape::ty(out, ty, k)?;
    }
    out.push("): Call<", k)?;
    if op.verdict.is_some() {
        out.push("Verdict<", k)?;
    }
    shape::ty(out, op.result, k)?;
    if let Some(error) = op.verdict {
        out.push(", ", k)?;
        out.push(error, k)?;
        out.push(">", k)?;
    }
    out.push("> = ", k)?;
    match op.body {
        Body::Sum { payload, .. } if nested => {
            shape::ty(out, id, k)?;
            out.push(
                if payload {
                    ".make(store, value)"
                } else {
                    ".empty(store)"
                },
                k,
            )?;
        }
        Body::TupleMake if nested => {
            shape::ty(out, id, k)?;
            out.push(".make(store, p0, p1)", k)?;
        }
        Body::ListMake if nested => {
            shape::ty(out, id, k)?;
            out.push(".empty(store)", k)?;
        }
        Body::Sum {
            owner,
            observation,
            case,
            payload,
        } => {
            out.push(owner, k)?;
            out.push(".make(store, ", k)?;
            for index in 0..witnesses {
                element(out, id, index, k)?;
                out.push(", ", k)?;
            }
            out.push(observation, k)?;
            out.push(".", k)?;
            out.push(case, k)?;
            if payload {
                out.push("(value)", k)?;
            }
            out.push(")", k)?;
        }
        Body::TupleMake => {
            out.push("LTuple2.make(store, ", k)?;
            element(out, id, 0, k)?;
            out.push(", p0, ", k)?;
            element(out, id, 1, k)?;
            out.push(", p1)", k)?;
        }
        Body::ListMake => {
            out.push("LList.fromValues(store, ", k)?;
            element(out, id, 0, k)?;
            out.push(", emptyList())", k)?;
        }
        Body::ArrayMake => {
            shape::ty(out, id, k)?;
            out.push(".create(store, ", k)?;
            element(out, id, 0, k)?;
            out.push(", listOf(", k)?;
            for (index, _) in op.args.types().enumerate() {
                if index > 0 {
                    out.push(", ", k)?;
                }
                arg(out, index, k)?;
            }
            out.push("))", k)?;
        }
        Body::CollectionMake(method) => {
            out.push("construction.", k)?;
            out.push(method, k)?;
            out.push("(", k)?;
            for index in 0..witnesses {
                if index > 0 {
                    out.push(", ", k)?;
                }
                element(out, id, index, k)?;
            }
            out.push(")", k)?;
        }
        Body::Range(_) | Body::DebugLimitsMake => return Err(E::GraphInvalid),
        Body::Receiver(method) => {
            out.push("p0.", k)?;
            out.push(method, k)?;
            out.push("(", k)?;
            for (index, _) in op.args.types().enumerate().skip(1) {
                if index > 1 {
                    out.push(", ", k)?;
                }
                arg(out, index, k)?;
            }
            out.push(")", k)?;
        }
    }
    out.push("\n", k)
}
