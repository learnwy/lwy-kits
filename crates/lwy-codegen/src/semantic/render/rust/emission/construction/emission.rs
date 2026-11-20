//! Actual stable typed construction classes, recorded while their declarations are written.
use super::super::registered_factory::Constructor;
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

use super::{RustConstructionStageV1, RustConstructionV1};
fn target(frame: Option<&str>, name: &str, k: &mut Kernel<'_, '_>) -> Result<EmittedSymbol, E> {
    let mut module = Vec::new();
    k.admit_items(3)?;
    module.try_reserve_exact(3).map_err(|_| E::Limit)?;
    module.push(k.copy(&"crate".to_owned())?);
    module.push(k.copy(&"constructions".to_owned())?);
    if let Some(frame) = frame {
        module.push(k.copy(&frame.to_owned())?);
    }
    Ok(EmittedSymbol {
        module,
        name: k.copy(&name.to_owned())?,
        artifact: k.copy(&"src/constructions.rs".to_owned())?,
    })
}
fn fields<'a>(c: &Constructor<'a>) -> Result<&'a [RenderedField], E> {
    match &c.node.shape {
        TypeShape::Record { fields, .. } => Ok(fields),
        TypeShape::Union { cases, .. } => Ok(&cases[c.case].fields),
        TypeShape::Enum { .. } | TypeShape::Newtype { .. } => Ok(&[]),
        _ => Err(E::GraphInvalid),
    }
}
fn field(
    r: &TypeEmissionRequest,
    c: &Constructor<'_>,
    index: usize,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    out.push("entries.definitions.", k)?;
    if matches!(c.node.shape, TypeShape::Union { .. })
        && crate::semantic::render::rust::nominal::union::general(r, c.node, c.case, k)?
    {
        return crate::semantic::render::rust::nominal::union::member(
            "u", c.node.id, c.case, index, out, k,
        );
    }
    if matches!(c.node.shape, TypeShape::Record { .. }) {
        out.push("f", k)?;
        out.unsigned(u64::from(c.node.id.0), k)?;
        out.push("_", k)?;
        out.unsigned(index as u64, k)
    } else {
        out.push("p", k)?;
        out.unsigned(u64::from(c.node.id.0), k)?;
        out.push("_", k)?;
        out.unsigned(c.case as u64, k)?;
        out.push(".field()", k)
    }
}
fn failed(out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("Call::Completed(Err(e)) => { self.args.retire(); return Call::Completed(Err(e)); }, Call::Halted(s) => { self.args.retire(); return Call::Halted(s); }", k)
}
pub(in crate::semantic::render::rust) fn emit(
    r: &TypeEmissionRequest,
    constructors: &[Constructor<'_>],
    limit: u32,
    k: &mut Kernel<'_, '_>,
) -> Result<(Vec<u8>, Vec<RustConstructionV1>), E> {
    let mut declarations = Vec::new();
    let mut packets = Vec::new();
    k.admit_items((constructors.len() + r.graph.nodes.len()) as u64)?;
    packets
        .try_reserve_exact(constructors.len() + r.graph.nodes.len())
        .map_err(|_| E::Limit)?;
    for c in constructors {
        packets.push(Constructor {
            node: c.node,
            case: c.case,
            name: k.copy(&c.name)?,
            member: c.member,
            form: c.form,
        });
    }
    for node in &r.graph.nodes {
        k.unit()?;
        let count = match &node.shape {
            TypeShape::Record { .. } | TypeShape::Newtype { .. } => 1,
            TypeShape::Enum { cases, .. } => cases.len(),
            TypeShape::Union { cases, .. } => cases.len(),
            _ => 0,
        };
        for case in 0..count {
            let mut found = false;
            for c in constructors {
                k.unit()?;
                found |= c.node.id == node.id && c.case == case;
            }
            if found {
                continue;
            }
            let member = match &node.shape {
                TypeShape::Enum { cases, .. } => Some(cases[case].name.as_str()),
                TypeShape::Union { cases, .. } => Some(cases[case].name.as_str()),
                _ => None,
            };
            k.admit_items(1)?;
            packets.try_reserve(1).map_err(|_| E::Limit)?;
            packets.push(Constructor {
                node,
                case,
                name: names::operation(
                    node.id,
                    if member.is_some() { "case" } else { "make" },
                    member.map(|_| case),
                    k,
                )?,
                member,
                form: super::super::registered_factory::Form::Fields,
            });
        }
    }
    let bytes = text::encode(k, |out, k| {
        out.push("use lwy_app_core::{execution::{Call, Work}, value::{*, nominal::*}};\nuse crate::{Entries, values::*};\n", k)?;
        for c in &packets {
            k.unit()?;
            let name = text::string(k, |o, k| {
                o.push("C_", k)?;
                o.push(&c.name, k)
            })?;
            names::checked(&name, limit, k)?;
            let ty = names::ty(c.node.id, k)?;
            let start = out.position();
            out.push("pub(crate) struct ", k)?;
            out.push(&name, k)?;
            out.push(" { args: OwnedNominalArguments<", k)?;
            out.push(&ty, k)?;
            out.push("Marker> }\nimpl ", k)?;
            out.push(&name, k)?;
            out.push(" {\n", k)?;
            let open = out.position();
            out.push("pub(crate) fn open(work: &mut Work, entries: &Entries) -> HostCall<Self> {\nentries.definitions.p", k)?;
            out.unsigned(u64::from(c.node.id.0), k)?;
            out.push("_", k)?;
            out.unsigned(c.case as u64, k)?;
            out.push(
                ".owning_arguments(work).map(|r| r.map(|args| Self { args })) }\n",
                k,
            )?;
            let open_span = ByteRange {
                start: open,
                end: out.position(),
            };
            let base = if matches!(c.node.shape, TypeShape::Record { .. }) {
                let start = out.position();
                out.push("pub(crate) fn base(&mut self, work: &mut Work, value: &", k)?;
                out.push(&ty, k)?;
                out.push(
                    ") -> HostCall<()> { self.args.set_base(work, &value.inner) }\n",
                    k,
                )?;
                Some((
                    target(Some(&name), "base", k)?,
                    ByteRange {
                        start,
                        end: out.position(),
                    },
                ))
            } else {
                None
            };
            let mut stages = Vec::new();
            let underlying = match c.node.shape {
                TypeShape::Newtype { underlying, .. } => Some(underlying),
                _ => None,
            };
            let stage_fields = fields(c)?
                .iter()
                .map(Some)
                .chain(underlying.iter().map(|_| None));
            for (index, field_definition) in stage_fields.enumerate() {
                let (stored, supplied, optional) = if let Some(f) = field_definition {
                    (rep::field_reference(r, f, k)?, f.ty, f.optional)
                } else {
                    let ty = underlying.ok_or(E::GraphInvalid)?;
                    (ty, ty, false)
                };
                let method = text::string(k, |o, k| {
                    o.push("stage_", k)?;
                    o.unsigned(index as u64, k)
                })?;
                let span = out.position();
                out.push("pub(crate) fn ", k)?;
                out.push(&method, k)?;
                out.push(
                    "(&mut self, work: &mut Work, store: &mut Store, entries: &Entries, value: ",
                    k,
                )?;
                let borrowed = super::input::parameter(r, stored, out, k)?;
                out.push(") -> HostCall<()> { let _ = &store;\n", k)?;
                let temporary = super::input::root(r, stored, out, k)?;
                out.push(
                    if temporary {
                        "self.args.set_owned(work, &"
                    } else {
                        "self.args.set(work, &"
                    },
                    k,
                )?;
                field(r, c, index, out, k)?;
                out.push(", root) }\n", k)?;
                let stage_span = ByteRange {
                    start: span,
                    end: out.position(),
                };
                let supply = if optional {
                    let method = text::string(k, |o, k| {
                        o.push("supply_", k)?;
                        o.unsigned(index as u64, k)
                    })?;
                    let start = out.position();
                    out.push("pub(crate) fn ", k)?;
                    out.push(&method, k)?;
                    out.push("(&mut self, work: &mut Work, store: &mut Store, entries: &Entries, value: ", k)?;
                    let borrowed = super::input::parameter(r, supplied, out, k)?;
                    out.push(") -> HostCall<()> {\n", k)?;
                    let temporary = super::input::root(r, supplied, out, k)?;
                    out.push(
                        "let wrapped = store.present(work, &entries.definitions.s",
                        k,
                    )?;
                    out.unsigned(u64::from(stored.0), k)?;
                    out.push(
                        if temporary {
                            ", &root);\n"
                        } else {
                            ", root);\n"
                        },
                        k,
                    )?;
                    super::input::release(temporary, out, k)?;
                    out.push("let wrapped = match wrapped { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => { self.args.fail(); return Call::Completed(Err(e)); }, Call::Halted(s) => { self.args.fail(); return Call::Halted(s); } };\nself.args.set_owned(work, &", k)?;
                    field(r, c, index, out, k)?;
                    out.push(", wrapped) }\n", k)?;
                    Some((
                        target(Some(&name), &method, k)?,
                        ByteRange {
                            start,
                            end: out.position(),
                        },
                        borrowed,
                    ))
                } else {
                    None
                };
                if out.is_writing() {
                    k.admit_items(1)?;
                    stages.try_reserve(1).map_err(|_| E::Limit)?;
                    stages.push(RustConstructionStageV1 {
                        stored,
                        supplied,
                        borrowed,
                        stage: target(Some(&name), &method, k)?,
                        span: stage_span,
                        supply,
                    });
                }
            }
            let finish = out.position();
            out.push("pub(crate) fn finish(mut self, work: &mut Work, store: &mut Store, entries: &Entries) -> HostCall<", k)?;
            out.push(&ty, k)?;
            out.push("> {\nlet _ = (&store, &entries);\n", k)?;
            for (index, f) in fields(c)?.iter().enumerate() {
                if !f.optional {
                    continue;
                }
                out.push("let set = match self.args.is_set(&", k)?;
                field(r, c, index, out, k)?;
                out.push(") { Ok(v) => v, Err(e) => { self.args.retire(); return Call::Completed(Err(e)); } };\nif !set { let temporary = match store.absent(work, &entries.definitions.s", k)?;
                out.unsigned(u64::from(rep::field_reference(r, f, k)?.0), k)?;
                out.push(") { Call::Completed(Ok(v)) => v, ", k)?;
                failed(out, k)?;
                out.push(" }; let result = self.args.set(work, &", k)?;
                field(r, c, index, out, k)?;
                out.push(", &temporary); temporary.release(); match result { Call::Completed(Ok(())) => {}, ", k)?;
                failed(out, k)?;
                out.push(" } }\n", k)?;
            }
            out.push("self.args.make(work).map(|r| r.map(|inner| ", k)?;
            out.push(&ty, k)?;
            out.push(" { inner })) }\n", k)?;
            let finish_span = ByteRange {
                start: finish,
                end: out.position(),
            };
            let retire = out.position();
            out.push("pub(crate) fn retire(self) { self.args.retire(); }\n", k)?;
            let retire_span = ByteRange {
                start: retire,
                end: out.position(),
            };
            out.push("}\n", k)?;
            if out.is_writing() {
                k.admit_items(1)?;
                declarations.try_reserve(1).map_err(|_| E::Limit)?;
                declarations.push(RustConstructionV1 {
                    ty: c.node.id,
                    member: c.member.map(|m| k.copy(&m.to_owned())).transpose()?,
                    frame: target(None, &name, k)?,
                    span: ByteRange {
                        start,
                        end: out.position(),
                    },
                    open: (target(Some(&name), "open", k)?, open_span),
                    stages,
                    base,
                    repeat: None,
                    counted: false,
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
    for declaration in &mut declarations {
        declaration.artifact = k.copy(&digest)?;
    }
    Ok((bytes, declarations))
}
