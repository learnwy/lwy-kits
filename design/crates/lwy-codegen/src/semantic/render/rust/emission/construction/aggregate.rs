//! Concrete tuple/list/array packets over the original typed SDK staging owners.
use super::{RustConstructionStageV1, RustConstructionV1, input};
use crate::semantic::render::rust::{
    names, representation as rep,
    text::{self, Text},
};
use crate::semantic::{
    graph::*,
    request::{ByteRange, TypeEmissionRequest},
    symbol::EmittedSymbol,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn target(
    frame: Option<&str>,
    name: &str,
    k: &mut Kernel<'_, '_>,
) -> Result<EmittedSymbol, E> {
    let mut module = Vec::new();
    k.admit_items(3)?;
    module.try_reserve_exact(3).map_err(|_| E::Limit)?;
    module.push(k.copy(&"crate".to_owned())?);
    module.push(k.copy(&"aggregate_constructions".to_owned())?);
    if let Some(frame) = frame {
        module.push(k.copy(&frame.to_owned())?);
    }
    Ok(EmittedSymbol {
        module,
        name: k.copy(&name.to_owned())?,
        artifact: k.copy(&"src/aggregate_constructions.rs".to_owned())?,
    })
}
fn stage(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    child: TypeId,
    index: Option<usize>,
    name: &str,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<RustConstructionStageV1, E> {
    let method = text::string(k, |o, k| {
        o.push("stage", k)?;
        if let Some(index) = index {
            o.push("_", k)?;
            o.unsigned(index as u64, k)?;
        }
        Ok(())
    })?;
    let start = out.position();
    out.push("pub(crate) fn ", k)?;
    out.push(&method, k)?;
    out.push(
        "(&mut self, work: &mut Work, store: &mut Store, entries: &Entries, ",
        k,
    )?;
    if index.is_none() {
        out.push("position: usize, ", k)?;
    }
    out.push("value: ", k)?;
    let borrowed = input::parameter(r, child, out, k)?;
    out.push(") -> HostCall<()> { let _ = &store;\n", k)?;
    let temporary = input::root(r, child, out, k)?;
    out.push(
        if temporary {
            "self.args.set_owned(work, "
        } else {
            "self.args.set(work, "
        },
        k,
    )?;
    if let Some(index) = index {
        out.push("&entries.definitions.e", k)?;
        out.unsigned(u64::from(node.id.0), k)?;
        out.push("_", k)?;
        out.unsigned(index as u64, k)?;
    } else {
        out.push("position", k)?;
    }
    out.push(", root) }\n", k)?;
    Ok(RustConstructionStageV1 {
        stored: child,
        supplied: child,
        borrowed,
        stage: target(Some(name), &method, k)?,
        span: ByteRange {
            start,
            end: out.position(),
        },
        supply: None,
    })
}
pub(in crate::semantic::render::rust) fn emit(
    r: &TypeEmissionRequest,
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<(Vec<u8>, Vec<RustConstructionV1>), E> {
    let mut declarations = Vec::new();
    let bytes = text::encode(k, |out, k| {
        out.push("use lwy_app_core::{execution::{Call, Work}, value::{*, tuple::*}};\nuse crate::{Entries, values::*};\n", k)?;
        for node in &r.graph.nodes {
            k.unit()?;
            super::sum::emit(r, node, limit, out, &mut declarations, k)?;
            super::keyed::emit(r, node, limit, out, &mut declarations, k)?;
            let (tuple, element, counted) = match &node.shape {
                TypeShape::Tuple(items) => (Some(items.as_slice()), None, false),
                TypeShape::Scalar(ScalarKind::Unit) => (Some(&[][..]), None, false),
                TypeShape::List(element) | TypeShape::Array { element, .. } => {
                    (None, Some(*element), true)
                }
                _ => continue,
            };
            let name = text::string(k, |o, k| {
                o.push("A_", k)?;
                o.push(&names::ty(node.id, k)?, k)
            })?;
            names::checked(&name, limit, k)?;
            let start = out.position();
            out.push("pub(crate) struct ", k)?;
            out.push(&name, k)?;
            out.push(" { args: ", k)?;
            match tuple {
                Some([]) => out.push("UnitArguments", k)?,
                Some(_) => {
                    out.push("TupleArguments<", k)?;
                    out.push(&names::ty(node.id, k)?, k)?;
                    out.push("Marker>", k)?;
                }
                None => {
                    out.push("SequenceArguments<", k)?;
                    rep::kind(r, element.ok_or(E::GraphInvalid)?, out, k)?;
                    out.push(", ", k)?;
                    rep::kind(r, node.id, out, k)?;
                    out.push(">", k)?;
                }
            }
            out.push(" }\nimpl ", k)?;
            out.push(&name, k)?;
            out.push(" {\n", k)?;
            let open_start = out.position();
            out.push("pub(crate) fn open(work: &mut Work, entries: &Entries", k)?;
            if counted {
                out.push(", count: usize", k)?;
            }
            out.push(") -> HostCall<Self> { entries.definitions.", k)?;
            out.push(
                if tuple.is_some_and(|items| !items.is_empty()) {
                    "t"
                } else {
                    "s"
                },
                k,
            )?;
            out.unsigned(u64::from(node.id.0), k)?;
            if tuple.is_some_and(|items| !items.is_empty()) {
                out.push(".arguments(work)", k)?;
            } else {
                out.push(".construction_arguments(work", k)?;
                if counted {
                    out.push(", count", k)?;
                }
                out.push(")", k)?;
            }
            out.push(".map(|r| r.map(|args| Self { args })) }\n", k)?;
            let open_span = ByteRange {
                start: open_start,
                end: out.position(),
            };
            let mut stages = Vec::new();
            if let Some(children) = tuple {
                for (index, child) in children.iter().enumerate() {
                    let row = stage(r, node, *child, Some(index), &name, out, k)?;
                    if out.is_writing() {
                        k.admit_items(1)?;
                        stages.try_reserve(1).map_err(|_| E::Limit)?;
                        stages.push(row);
                    }
                }
            }
            let repeat = if let Some(element) = element {
                Some(stage(r, node, element, None, &name, out, k)?)
            } else {
                None
            };
            let finish_start = out.position();
            out.push("pub(crate) fn finish(self, work: &mut Work, store: &mut Store, entries: &Entries) -> HostCall<", k)?;
            out.push(&names::ty(node.id, k)?, k)?;
            out.push("> { let _ = (store, entries); self.args.make(work) }\n", k)?;
            let finish_span = ByteRange {
                start: finish_start,
                end: out.position(),
            };
            let retire_start = out.position();
            out.push("pub(crate) fn retire(self) { self.args.retire(); }\n", k)?;
            let retire_span = ByteRange {
                start: retire_start,
                end: out.position(),
            };
            out.push("}\n", k)?;
            if out.is_writing() {
                k.admit_items(1)?;
                declarations.try_reserve(1).map_err(|_| E::Limit)?;
                declarations.push(RustConstructionV1 {
                    ty: node.id,
                    member: None,
                    frame: target(None, &name, k)?,
                    span: ByteRange {
                        start,
                        end: out.position(),
                    },
                    open: (target(Some(&name), "open", k)?, open_span),
                    stages,
                    base: None,
                    repeat,
                    counted,
                    finish: (target(Some(&name), "finish", k)?, finish_span),
                    retire: (target(Some(&name), "retire", k)?, retire_span),
                    projection: false,
                    artifact: Digest(String::new()),
                });
            }
        }
        Ok(())
    })?;
    let digest = k.digest(&bytes)?;
    for row in &mut declarations {
        row.artifact = k.copy(&digest)?;
    }
    Ok((bytes, declarations))
}
