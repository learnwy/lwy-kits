//! Authenticated ordinary Range projection. APP owns range normalization and sequence work.
use super::family::{self, Args, Operation};
use crate::semantic::render::kotlin::emission::structure::source::Spans;
use crate::semantic::render::kotlin::{
    debug_support, shape,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    range_protocol::RangeProtocolBindingV1,
    request::*,
    symbol::SymbolRole,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::*,
    validate::*,
};

#[derive(Clone, Copy)]
pub(in crate::semantic::render::kotlin::emission) enum Body {
    Make,
    Count,
    At,
    Reverse,
    Equal,
    Debug,
}

#[derive(Clone, Copy, Default)]
pub(in crate::semantic::render::kotlin::emission) struct Scalars {
    pub unit: Option<TypeId>,
    pub index: Option<TypeId>,
    pub boolean: Option<TypeId>,
    pub step: Option<TypeId>,
}

pub(in crate::semantic::render::kotlin::emission) fn binding<'a>(
    bindings: &'a [RangeProtocolBindingV1],
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<&'a RangeProtocolBindingV1>, E> {
    k.find(bindings, &id, |binding| &binding.range)
}

pub(in crate::semantic::render::kotlin::emission) fn private_wire(
    request: &TypeEmissionRequest,
    bindings: &[RangeProtocolBindingV1],
    node: &TypeNode,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    if k.find(bindings, &node.id, |binding| &binding.wire)?
        .is_none()
    {
        return Ok(false);
    }
    if k.contains(&request.graph.roots, &node.id)? || !node.derives.is_empty() {
        return Err(E::RangeMismatch);
    }
    Ok(true)
}

pub(in crate::semantic::render::kotlin::emission) fn admit(
    node: &TypeNode,
    binding: Option<&RangeProtocolBindingV1>,
    scalars: Scalars,
    debug: Option<debug_support::Plan>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), RenderRejected> {
    use crate::semantic::render::kotlin::driver::{reject, wire_error};
    let missing = |message| {
        reject(
            ValidationIssue::Kind,
            RenderRejectCode::ContractMismatch,
            message,
            Some(node.origin),
        )
    };
    if binding.is_none() {
        return Err(missing(
            "Kotlin Range requires an approved structural Range attachment",
        ));
    }
    if scalars.step.is_none() || scalars.index.is_none() {
        return Err(missing(
            "Kotlin Range operations require Int64 step and UInt64 index graph nodes",
        ));
    }
    for derive in &node.derives {
        k.unit().map_err(wire_error)?;
        match derive.protocol.as_str() {
            "Eq" if scalars.boolean.is_some() => {}
            "Debug" if debug.is_some() && scalars.unit.is_some() => {}
            "Eq" => return Err(missing("Kotlin Range Eq needs the Bool result graph node")),
            "Debug" => {
                return Err(missing(
                    "Kotlin Range Debug requires an approved typed DebugLimits support reference and Result<String, SizeError> association",
                ));
            }
            "Hash" => {
                return Err(missing(
                    "Kotlin Range Hash requires a qualified engine-issued contribution port",
                ));
            }
            "StateData" => {
                return Err(missing(
                    "Kotlin Range StateData requires a typed APP Range witness",
                ));
            }
            _ => {
                return Err(missing(
                    "This Kotlin Range derive has no admitted operation",
                ));
            }
        }
    }
    Ok(())
}

pub(in crate::semantic::render::kotlin::emission) fn operations(
    node: &TypeNode,
    integer: TypeId,
    scalars: Scalars,
    debug: Option<debug_support::Plan>,
    k: &mut Kernel<'_, '_>,
) -> Result<[Option<Operation>; 6], E> {
    use ValueOperationRoleV1::{Debug, Equal, Make, Project, Update};
    let mut eq = false;
    let mut selected_debug = false;
    for derive in &node.derives {
        k.unit()?;
        eq |= derive.protocol == "Eq";
        selected_debug |= derive.protocol == "Debug";
    }
    let id = node.id;
    let index = scalars.index.ok_or(E::MissingReference)?;
    let step = scalars.step.ok_or(E::MissingReference)?;
    let op = |suffix, role, member, args, result, store, body| {
        Some(Operation {
            suffix,
            role,
            symbol: if role == Make {
                Some(SymbolRole::Constructor)
            } else {
                None
            },
            member: (role != Make).then_some(member),
            args,
            result,
            store,
            verdict: None,
            body: family::Body::Range(body),
        })
    };
    Ok([
        op(
            "_make",
            Make,
            "new",
            Args::Three(integer, integer, step),
            id,
            false,
            Body::Make,
        ),
        op(
            "_count",
            Project,
            "count",
            Args::One(id),
            index,
            false,
            Body::Count,
        ),
        op(
            "_at",
            Project,
            "at",
            Args::Two(id, index),
            integer,
            false,
            Body::At,
        ),
        op(
            "_reverse",
            Update,
            "reverse",
            Args::One(id),
            id,
            true,
            Body::Reverse,
        ),
        if eq {
            op(
                "_equal",
                Equal,
                "equal",
                Args::Two(id, id),
                scalars.boolean.ok_or(E::MissingReference)?,
                true,
                Body::Equal,
            )
        } else {
            None
        },
        if selected_debug {
            let debug = debug.ok_or(E::MissingReference)?;
            op(
                "_debug",
                Debug,
                "debug",
                Args::Two(id, debug.limits),
                debug.result,
                true,
                Body::Debug,
            )
        } else {
            None
        },
    ])
}

fn integer(
    kind: ScalarKind,
) -> Result<(&'static str, &'static str, &'static str, &'static str), E> {
    Ok(match kind {
        ScalarKind::Int8 => ("INT8", "signed", "Long", "Byte"),
        ScalarKind::Int16 => ("INT16", "signed", "Long", "Short"),
        ScalarKind::Int32 => ("INT32", "signed", "Long", "Int"),
        ScalarKind::Int64 => ("INT64", "signed", "Long", "Long"),
        ScalarKind::UInt8 => ("UINT8", "unsigned", "ULong", "UByte"),
        ScalarKind::UInt16 => ("UINT16", "unsigned", "ULong", "UShort"),
        ScalarKind::UInt32 => ("UINT32", "unsigned", "ULong", "UInt"),
        ScalarKind::UInt64 => ("UINT64", "unsigned", "ULong", "ULong"),
        _ => return Err(E::RangeMismatch),
    })
}

pub(in crate::semantic::render::kotlin::emission) fn generate(
    request: &TypeEmissionRequest,
    id: TypeId,
    integer_id: TypeId,
    plan: &TargetPackagePlanV1,
    operations: &[Option<Operation>; 6],
    factory: Option<(&str, TypeId)>,
    k: &mut Kernel<'_, '_>,
) -> Result<
    (
        Vec<u8>,
        Spans,
        Vec<crate::semantic::render::kotlin::emission_ir::Declaration>,
    ),
    E,
> {
    let TypeShape::Scalar(kind) = shape::find(&request.graph.nodes, integer_id, k)?.shape else {
        return Err(E::RangeMismatch);
    };
    let (kind, conversion, wide, narrow) = integer(kind)?;
    let mut spans: Spans = Default::default();
    let mut records = Vec::new();
    let bytes = text::encode(k, |out, k| {
        out.push("package ", k)?;
        out.push(&plan.package.public_entry, k)?;
        out.push("\n\nimport learnwy.app.values.*\nimport learnwy.app.values.execution.*\nimport learnwy.app.std.*\n\n", k)?;
        let start = out.position();
        template(
            include_str!("range-class.kt.in"),
            out,
            id,
            integer_id,
            &[kind, conversion, wide, narrow],
            k,
        )?;
        spans[0] = Some(span(start, out));
        for (index, op) in operations.iter().flatten().enumerate() {
            let start = out.position();
            operation(out, id, *op, &plan.package.public_entry, k)?;
            spans[index + 1] = Some(span(start, out));
        }
        if let Some((path, unit)) = factory {
            // text::encode sizes and then writes; retain only the writing pass's records.
            records = Vec::new();
            super::range_factory::source(out, id, unit, path, plan, &mut records, k)?;
        }
        Ok(())
    })?;
    if records.is_empty() {
        return Ok((bytes, spans, Vec::new()));
    }
    let declarations = super::range_factory::declarations(&bytes, records, k)?;
    Ok((bytes, spans, declarations))
}

fn span(start: u64, out: &Text) -> ByteRange {
    ByteRange {
        start,
        end: out.position(),
    }
}

fn template(
    template: &str,
    out: &mut Text,
    id: TypeId,
    child: TypeId,
    tokens: &[&str; 4],
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    for (i, segment) in template.split('@').enumerate() {
        if i % 2 == 0 {
            out.push(segment, k)?;
        } else {
            match segment {
                "range" => shape::ty(out, id, k)?,
                "integer" => shape::ty(out, child, k)?,
                "kind" => out.push(tokens[0], k)?,
                "conversion" => out.push(tokens[1], k)?,
                "wide" | "narrow" => {
                    if tokens[2] != tokens[3] {
                        let target = if segment == "wide" {
                            tokens[2]
                        } else {
                            tokens[3]
                        };
                        out.push(".to", k)?;
                        out.push(target, k)?;
                        out.push("()", k)?;
                    }
                }
                _ => return Err(E::Encoding),
            }
        }
    }
    Ok(())
}

fn operation(
    out: &mut Text,
    id: TypeId,
    op: Operation,
    package: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let family::Body::Range(body) = op.body else {
        return Err(E::GraphInvalid);
    };
    out.push("public fun ", k)?;
    shape::ty(out, id, k)?;
    out.push(op.suffix, k)?;
    out.push("(", k)?;
    let context = match super::ir::context(op) {
        crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Work => "work: Work, ",
        crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Store => {
            "store: ValueStore, "
        }
        crate::semantic::render::kotlin::emission_ir::KotlinContextV1::None => "",
        crate::semantic::render::kotlin::emission_ir::KotlinContextV1::Collections => {
            return Err(E::ProjectionMismatch);
        }
    };
    out.push(context, k)?;
    for (index, arg) in op.args.types().enumerate() {
        if index > 0 {
            out.push(", ", k)?;
        }
        out.push(["p0: ", "p1: ", "p2: "][index], k)?;
        if matches!(body, Body::Debug) && index == 1 {
            out.push(package, k)?;
            out.push(".debug_limits.", k)?;
        }
        shape::ty(out, arg, k)?;
    }
    let (prefix, suffix) = match body {
        Body::Make | Body::At => ("Verdict<", ", RangeError>"),
        Body::Count => ("", ""),
        Body::Reverse | Body::Equal | Body::Debug => ("Call<", ">"),
    };
    out.push("): ", k)?;
    out.push(prefix, k)?;
    shape::ty(out, op.result, k)?;
    out.push(suffix, k)?;
    out.push(" = ", k)?;
    match body {
        Body::Make => {
            shape::ty(out, id, k)?;
            out.push(".between(p0, p1, p2)", k)?;
        }
        Body::Count => out.push("p0.owner.count", k)?,
        Body::At => out.push("p0.at(p1)", k)?,
        Body::Reverse => out.push("p0.reverse(work)", k)?,
        Body::Equal => out.push("RangeOps.equal(work, p0.owner, p1.owner)", k)?,
        Body::Debug => out.push(
            "RangeDebug.formatOwned(store, p0.owner, p1.max_depth, p1.max_bytes)",
            k,
        )?,
    }
    out.push("\n", k)
}
