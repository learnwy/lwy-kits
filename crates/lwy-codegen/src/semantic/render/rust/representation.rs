use crate::semantic::render::rust::{
    names,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn node<'a>(
    r: &'a TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<&'a TypeNode, E> {
    k.find(&r.graph.nodes, &id, |n| &n.id)?
        .ok_or(E::MissingReference)
}
pub(super) fn identity(shape: &TypeShape) -> Option<&ConcreteTypeIdentity> {
    match shape {
        TypeShape::Record { identity, .. }
        | TypeShape::Union { identity, .. }
        | TypeShape::Enum { identity, .. }
        | TypeShape::Newtype { identity, .. } => Some(identity),
        _ => None,
    }
}
pub(super) fn kind(
    r: &TypeEmissionRequest,
    id: TypeId,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match &node(r, id, k)?.shape {
        TypeShape::Scalar(s) => out.push(scalar_kind(*s)?, k),
        TypeShape::Callable(_) => {
            out.push("Callable<", k)?;
            out.push(&names::ty(id, k)?, k)?;
            out.push("Marker>", k)
        }
        TypeShape::Tuple(items) => {
            if items.is_empty() {
                return out.push("Unit", k);
            }
            out.push("Tuple<", k)?;
            out.push(&names::ty(id, k)?, k)?;
            out.push("Marker>", k)
        }
        shape if identity(shape).is_some() => {
            out.push("Nominal<", k)?;
            out.push(&names::ty(id, k)?, k)?;
            out.push("Marker>", k)
        }
        TypeShape::Range(_)
        | TypeShape::Set(_)
        | TypeShape::Map { .. }
        | TypeShape::List(_)
        | TypeShape::Nullable(_)
        | TypeShape::Presence(_)
        | TypeShape::Option(_)
        | TypeShape::Array { .. }
        | TypeShape::Result { .. }
        | TypeShape::Outcome { .. } => {
            out.push("K", k)?;
            out.unsigned(u64::from(id.0), k)
        }
        _ => Err(E::HelperMismatch),
    }
}
pub(super) fn field_kind(
    r: &TypeEmissionRequest,
    f: &RenderedField,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if f.optional {
        out.push("Presence<", k)?;
    }
    kind(r, f.ty, out, k)?;
    if f.optional {
        out.push(">", k)?;
    }
    Ok(())
}
pub(super) fn field_reference(
    r: &TypeEmissionRequest,
    f: &RenderedField,
    k: &mut Kernel<'_, '_>,
) -> Result<TypeId, E> {
    if !f.optional {
        return Ok(f.ty);
    }
    for n in &r.graph.nodes {
        k.unit()?;
        if matches!(n.shape, TypeShape::Presence(t) if t == f.ty) {
            return Ok(n.id);
        }
    }
    Err(E::MissingReference)
}
pub(super) fn scalar(
    r: &TypeEmissionRequest,
    kind: ScalarKind,
    k: &mut Kernel<'_, '_>,
) -> Result<TypeId, E> {
    for n in &r.graph.nodes {
        k.unit()?;
        if matches!(n.shape, TypeShape::Scalar(s) if s == kind) {
            return Ok(n.id);
        }
    }
    Err(E::MissingReference)
}
pub(super) fn declaration(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if identity(&n.shape).is_some() {
        return super::nominal::value(r, n, out, k);
    }
    if matches!(&n.shape, TypeShape::Callable(_))
        || matches!(&n.shape, TypeShape::Tuple(items) if !items.is_empty())
    {
        out.push("pub enum ", k)?;
        out.push(&names::ty(n.id, k)?, k)?;
        out.push("Marker {}\n", k)?;
    }
    out.push("pub type K", k)?;
    out.unsigned(u64::from(n.id.0), k)?;
    out.push(" = ", k)?;
    match n.shape {
        TypeShape::Set(t) => {
            out.push("Set<", k)?;
            kind(r, t, out, k)?;
            out.push(">", k)?;
        }
        TypeShape::Map { key, value } => {
            out.push("Map<", k)?;
            kind(r, key, out, k)?;
            out.push(", ", k)?;
            kind(r, value, out, k)?;
            out.push(">", k)?;
        }
        TypeShape::Range(t) => {
            out.push("RangeKind<", k)?;
            out.push(range_integer(r, t, k)?, k)?;
            out.push(">", k)?;
        }
        TypeShape::List(t)
        | TypeShape::Nullable(t)
        | TypeShape::Presence(t)
        | TypeShape::Option(t) => {
            out.push(
                match n.shape {
                    TypeShape::List(_) => "List<",
                    TypeShape::Nullable(_) => "Nullable<",
                    TypeShape::Presence(_) => "Presence<",
                    _ => "Option<",
                },
                k,
            )?;
            kind(r, t, out, k)?;
            out.push(">", k)?;
        }
        TypeShape::Array { element, length } => {
            out.push("Array<", k)?;
            kind(r, element, out, k)?;
            out.push(", ", k)?;
            out.unsigned(length, k)?;
            out.push(">", k)?;
        }
        TypeShape::Result { ok, error } | TypeShape::Outcome { success: ok, error } => {
            out.push(
                if matches!(n.shape, TypeShape::Result { .. }) {
                    "Result<"
                } else {
                    "Outcome<"
                },
                k,
            )?;
            kind(r, ok, out, k)?;
            out.push(", ", k)?;
            kind(r, error, out, k)?;
            out.push(">", k)?;
        }
        _ => kind(r, n.id, out, k)?,
    }
    out.push(";\npub type ", k)?;
    out.push(&names::ty(n.id, k)?, k)?;
    out.push(" = ", k)?;
    if stored(n) {
        out.push("Value<", k)?;
    }
    if matches!(n.shape, TypeShape::Scalar(ScalarKind::Unit))
        || matches!(&n.shape, TypeShape::Tuple(items) if items.is_empty())
    {
        out.push("()", k)?;
    } else {
        out.push("K", k)?;
        out.unsigned(u64::from(n.id.0), k)?;
    }
    if stored(n) {
        out.push(">", k)?;
    }
    out.push(";\n", k)?;
    let start = out.position();
    out.push("pub fn ", k)?;
    out.push(&names::operation(n.id, "clone", None, k)?, k)?;
    out.push("(work: &mut Work, value: &", k)?;
    out.push(&names::ty(n.id, k)?, k)?;
    out.push(") -> HostCall<", k)?;
    out.push(&names::ty(n.id, k)?, k)?;
    out.push(
        if stored(n) {
            "> { value.try_clone(work) }\n"
        } else {
            "> { work.charge(1).map(|()| Ok(*value)) }\n"
        },
        k,
    )?;
    out.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Clone,
        None,
        start,
        crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCall,
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::Work,
        k,
    )?;
    let start = out.position();
    out.push("pub fn ", k)?;
    out.push(&names::operation(n.id, "release", None, k)?, k)?;
    out.push("(value: ", k)?;
    out.push(&names::ty(n.id, k)?, k)?;
    out.push(
        if stored(n) {
            ") { value.release(); }\n"
        } else {
            ") { let _consumed = value; }\n"
        },
        k,
    )?;
    out.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Release,
        None,
        start,
        crate::semantic::render::rust::emission::emission_ir::RustResultV1::Release,
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::None,
        k,
    )?;
    if let TypeShape::Tuple(items) = &n.shape {
        crate::semantic::render::rust::emission::projection::tuple(r, n, items, out, k)?;
    }
    crate::semantic::render::rust::emission::builtin_sum::emit(r, n, out, k)
}
pub(super) fn stored(n: &TypeNode) -> bool {
    !matches!(
        n.shape,
        TypeShape::Scalar(ScalarKind::Unit | ScalarKind::Bool | ScalarKind::UInt64)
    ) && !matches!(&n.shape, TypeShape::Tuple(items) if items.is_empty())
}
pub(super) fn path(id: TypeId, k: &mut Kernel<'_, '_>) -> Result<String, E> {
    text::string(k, |o, k| {
        o.push("src/values/", k)?;
        o.push(&names::local(id, k)?, k)?;
        o.push(".rs", k)
    })
}

pub(super) fn scalar_kind(s: ScalarKind) -> Result<&'static str, E> {
    Ok(match s {
        ScalarKind::Unit => "Unit",
        ScalarKind::Never => "Never",
        ScalarKind::Bool => "bool",
        ScalarKind::Int8 => "Integer<Int8>",
        ScalarKind::Int16 => "Integer<Int16>",
        ScalarKind::Int32 => "Integer<Int32>",
        ScalarKind::Int64 => "Integer<Int64>",
        ScalarKind::UInt8 => "Integer<UInt8>",
        ScalarKind::UInt16 => "Integer<UInt16>",
        ScalarKind::UInt32 => "Integer<UInt32>",
        ScalarKind::UInt64 => "Integer<UInt64>",
        ScalarKind::Float32 => "Finite<Binary32>",
        ScalarKind::Float64 => "Finite<Binary64>",
        ScalarKind::BigInt => "BigIntKind",
        ScalarKind::Decimal => "DecimalKind",
        ScalarKind::Scalar => "Scalar",
        ScalarKind::String => "Text",
        ScalarKind::Bytes => "Bytes",
        ScalarKind::Json => "Json",
        ScalarKind::Duration => "Duration",
        ScalarKind::Regex => return Err(E::HelperMismatch),
    })
}

pub(super) fn range_integer(
    r: &TypeEmissionRequest,
    id: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<&'static str, E> {
    Ok(match node(r, id, k)?.shape {
        TypeShape::Scalar(ScalarKind::Int8) => "Int8",
        TypeShape::Scalar(ScalarKind::Int16) => "Int16",
        TypeShape::Scalar(ScalarKind::Int32) => "Int32",
        TypeShape::Scalar(ScalarKind::Int64) => "Int64",
        TypeShape::Scalar(ScalarKind::UInt8) => "UInt8",
        TypeShape::Scalar(ScalarKind::UInt16) => "UInt16",
        TypeShape::Scalar(ScalarKind::UInt32) => "UInt32",
        TypeShape::Scalar(ScalarKind::UInt64) => "UInt64",
        _ => return Err(E::GraphInvalid),
    })
}
