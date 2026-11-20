use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn port_type(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    case: usize,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match &n.shape {
        TypeShape::Record { .. } => {
            o.push("Case0<", k)?;
            o.push(&names::ty(n.id, k)?, k)?;
            o.push("Marker>", k)
        }
        TypeShape::Enum { .. } => {
            o.push("Case0<", k)?;
            o.push(&names::ty(n.id, k)?, k)?;
            o.push("Marker>", k)
        }
        TypeShape::Union { cases, .. } => {
            let fields = &cases[case].fields;
            if super::super::union::general(r, n, case, k)? {
                o.push("Case0<", k)?;
                o.push(&names::ty(n.id, k)?, k)?;
                return o.push("Marker>", k);
            }
            o.push(
                if fields.is_empty() {
                    "Case0<"
                } else {
                    "Case1<"
                },
                k,
            )?;
            o.push(&names::ty(n.id, k)?, k)?;
            o.push("Marker", k)?;
            if let Some(f) = fields.first() {
                o.push(", ", k)?;
                rep::field_kind(r, f, o, k)?;
            }
            o.push(">", k)
        }
        TypeShape::Newtype { underlying, .. } => {
            o.push("Case1<", k)?;
            o.push(&names::ty(n.id, k)?, k)?;
            o.push("Marker, ", k)?;
            rep::kind(r, *underlying, o, k)?;
            o.push(">", k)
        }
        _ => Err(E::GraphInvalid),
    }
}
pub(super) fn cases(n: &TypeNode) -> usize {
    match &n.shape {
        TypeShape::Enum { cases, .. } => cases.len(),
        TypeShape::Union { cases, .. } => cases.len(),
        _ => 1,
    }
}
pub(in crate::semantic::render::rust) fn source(
    r: &TypeEmissionRequest,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    o.push("use lwy_app_core::{execution::{Call, Work}, value::{*, nominal::*, tuple::*, callable::*, json::Jsons}};\nuse crate::values::*;\nmacro_rules! host { ($e:expr) => { match $e { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => return Call::Completed(Err(e)), Call::Halted(s) => return Call::Halted(s) } }; }\nmacro_rules! checked { ($e:expr) => { match $e { Ok(v) => v, Err(e) => return Call::Completed(Err(e)) } }; }\n", k)?;
    for n in &r.graph.nodes {
        if let Some(identity) = rep::identity(&n.shape) {
            o.push("pub(crate) const I", k)?;
            o.unsigned(u64::from(n.id.0), k)?;
            o.push(": ConcreteNominalIdentity = ", k)?;
            super::identity::source(r, identity, o, k)?;
            o.push(";\n", k)?;
        }
    }
    o.push("pub(crate) struct Definitions {\n _memory: lwy_app_core::execution::MemoryLease,\n _registry: NominalRegistry,\n pub(crate) key_seed: Option<u64>,\n/*lwy:source-fields*/\n", k)?;
    if r.graph
        .nodes
        .iter()
        .any(|n| matches!(n.shape, TypeShape::Scalar(ScalarKind::Json)))
    {
        o.push(" pub jsons: Jsons,\n", k)?;
    }
    for n in &r.graph.nodes {
        k.unit()?;
        o.push(" pub s", k)?;
        o.unsigned(u64::from(n.id.0), k)?;
        o.push(": Type<", k)?;
        rep::kind(r, n.id, o, k)?;
        o.push(">,\n", k)?;
        if let TypeShape::Tuple(items) = &n.shape {
            if !items.is_empty() {
                o.push("pub t", k)?;
                o.unsigned(u64::from(n.id.0), k)?;
                o.push(": TupleDefinition<", k)?;
                o.push(&names::ty(n.id, k)?, k)?;
                o.push("Marker>,\n", k)?;
                for (index, child) in items.iter().enumerate() {
                    o.push("pub e", k)?;
                    o.unsigned(u64::from(n.id.0), k)?;
                    o.push("_", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push(": TupleElement<", k)?;
                    o.push(&names::ty(n.id, k)?, k)?;
                    o.push("Marker, ", k)?;
                    rep::kind(r, *child, o, k)?;
                    o.push(">,\n", k)?;
                }
            }
        }
        super::super::union::definitions(r, n, o, k)?;
        if rep::identity(&n.shape).is_some() {
            o.push(" pub d", k)?;
            o.unsigned(u64::from(n.id.0), k)?;
            o.push(": NominalDefinition<", k)?;
            o.push(&names::ty(n.id, k)?, k)?;
            o.push("Marker>,\n", k)?;
            for i in 0..cases(n) {
                o.push(" pub p", k)?;
                o.unsigned(u64::from(n.id.0), k)?;
                o.push("_", k)?;
                o.unsigned(i as u64, k)?;
                o.push(": ", k)?;
                port_type(r, n, i, o, k)?;
                o.push(",\n", k)?;
            }
            if let TypeShape::Record { fields, .. } = &n.shape {
                for (index, field) in fields.iter().enumerate() {
                    o.push("pub f", k)?;
                    o.unsigned(u64::from(n.id.0), k)?;
                    o.push("_", k)?;
                    o.unsigned(index as u64, k)?;
                    o.push(": Field<", k)?;
                    o.push(&names::ty(n.id, k)?, k)?;
                    o.push("Marker, ", k)?;
                    rep::field_kind(r, field, o, k)?;
                    o.push(">,\n", k)?;
                }
            }
        }
    }
    o.push("}\nimpl Definitions { pub fn new(work: &mut Work, store: &mut Store, key_seed: Option<u64>) -> HostCall<Self> {\n", k)?;
    o.push("let memory = match work.reserve((std::mem::size_of::<Self>() + 2 * std::mem::size_of::<usize>()) as u64, 1) { Call::Completed(m) => m, Call::Halted(s) => return Call::Halted(s) };\n", k)?;
    super::schema::source(r, o, k)?;
    o.push("} }\n", k)
}
