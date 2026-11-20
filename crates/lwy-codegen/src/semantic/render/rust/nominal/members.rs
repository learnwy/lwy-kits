use crate::semantic::render::rust::{names, representation as rep, text::Text};
use crate::semantic::{
    graph::*,
    request::TypeEmissionRequest,
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn source(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    match &n.shape {
        TypeShape::Record { fields, .. } => {
            for (i, f) in fields.iter().enumerate() {
                projection(r, n, i, None, f, o, k)?;
                update(r, n, i, fields, o, k)?;
            }
        }
        TypeShape::Union { cases, .. } => {
            tags(n, cases.iter().map(|c| c.tag.as_str()), o, k)?;
            for (i, c) in cases.iter().enumerate() {
                for (field_index, f) in c.fields.iter().enumerate() {
                    {
                        projection(r, n, field_index, Some(i), f, o, k)?;
                        if field_index == 0
                            && !super::union::general(r, n, i, k)?
                            && matches!(rep::node(r,f.ty,k)?.shape,TypeShape::List(t) if t==n.id)
                        {
                            child(n, i, o, k)?;
                        }
                    }
                }
            }
        }
        TypeShape::Enum { cases, .. } => tags(n, cases.iter().map(|c| c.wire_name.as_str()), o, k)?,
        TypeShape::Newtype { underlying, .. } => newtype(r, n, *underlying, o, k)?,
        _ => {}
    }
    Ok(())
}
fn child(n: &TypeNode, case: usize, o: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    let start = o.position();
    let name = names::ty(n.id, k)?;
    o.push("pub fn ", k)?;
    o.push(&names::operation(n.id, "child", Some(case), k)?, k)?;
    o.push("(work: &mut Work, entries: &crate::Entries, value: &", k)?;
    o.push(&name, k)?;
    o.push(", index: Integer<UInt64>) -> HostCall<Option<", k)?;
    o.push(&name, k)?;
    o.push(">> { let list = match ", k)?;
    o.push(&names::operation(n.id, "project", Some(case), k)?, k)?;
    o.push("(work, entries, value) { Call::Completed(Ok(Some(v))) => v, Call::Completed(Ok(None)) => return Call::Completed(Ok(None)), Call::Completed(Err(e)) => return Call::Completed(Err(e)), Call::Halted(s) => return Call::Halted(s) };\n", k)?;
    o.push("let result = match list.at(work, index.to_unsigned().expect(\"UInt64\")) { Call::Completed(Ok(Some(root))) => match entries.definitions.d", k)?;
    o.unsigned(u64::from(n.id.0), k)?;
    o.push(
        ".adopt(work, root) { Ok(inner) => Call::Completed(Ok(Some(",
        k,
    )?;
    o.push(&name, k)?;
    o.push(" { inner }))), Err((e, root)) => { root.release(); Call::Completed(Err(e)) } }, Call::Completed(Ok(None)) => Call::Completed(Ok(None)), Call::Completed(Err(e)) => Call::Completed(Err(e)), Call::Halted(s) => Call::Halted(s) }; list.release(); result }\n", k)?;
    let TypeShape::Union { cases, .. } = &n.shape else {
        return Err(E::GraphInvalid);
    };
    let field = cases[case].fields.first().ok_or(E::GraphInvalid)?;
    let member = crate::semantic::render::rust::text::string(k, |out, k| {
        out.push(&cases[case].name, k)?;
        out.push(".", k)?;
        out.push(&field.name, k)?;
        out.push(".at", k)
    })?;
    o.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Project,
        Some(&member),
        start,
        crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCallOptional,
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::WorkEntries,
        k,
    )
}

fn projection(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    index: usize,
    case: Option<usize>,
    field: &RenderedField,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = o.position();
    let name = names::ty(n.id, k)?;
    o.push(
        if field.visibility == Visibility::Private {
            "pub(crate) fn "
        } else {
            "pub fn "
        },
        k,
    )?;
    o.push(
        &if let Some(case) = case {
            super::union::projection(n.id, case, index, k)?
        } else {
            names::operation(n.id, "project", Some(index), k)?
        },
        k,
    )?;
    o.push("(work: &mut Work, entries: &crate::Entries, value: &", k)?;
    o.push(&name, k)?;
    o.push(") -> HostCall<", k)?;
    if case.is_some() {
        o.push("Option<", k)?;
    }
    let returns = rep::field_reference(r, field, k)?;
    o.push(&names::ty(returns, k)?, k)?;
    if case.is_some() {
        o.push(">", k)?;
    }
    o.push("> { entries.definitions.", k)?;
    if let Some(case) = case {
        if super::union::general(r, n, case, k)? {
            super::union::member("u", n.id, case, index, o, k)?;
        } else {
            o.push("p", k)?;
            o.unsigned(u64::from(n.id.0), k)?;
            o.push("_", k)?;
            o.unsigned(case as u64, k)?;
            o.push(".field()", k)?;
        }
    } else {
        o.push("f", k)?;
        o.unsigned(u64::from(n.id.0), k)?;
        o.push("_", k)?;
        o.unsigned(index as u64, k)?;
    }
    o.push(".project(work, &value.inner)", k)?;
    if case.is_none() {
        o.push(".map(|r| r.and_then(|v| v.ok_or(HostMisuse::Type)))", k)?;
    }
    crate::semantic::render::rust::emission::projection::carrier(r, returns, case.is_some(), o, k)?;
    o.push(" }\n", k)?;
    let member = if let Some(case) = case {
        let TypeShape::Union { cases, .. } = &n.shape else {
            return Err(E::GraphInvalid);
        };
        crate::semantic::render::rust::text::string(k, |out, k| {
            out.push(&cases[case].name, k)?;
            out.push(".", k)?;
            out.push(&field.name, k)
        })?
    } else {
        k.copy(&field.name)?
    };
    o.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Project,
        Some(&member),
        start,
        if case.is_some() {
            crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCallOptional
        } else {
            crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCall
        },
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::WorkEntries,
        k,
    )
}
fn update(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    index: usize,
    fields: &[RenderedField],
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let start = o.position();
    let name = names::ty(n.id, k)?;
    o.push(
        if fields[index].visibility == Visibility::Private {
            "pub(crate) fn "
        } else {
            "pub fn "
        },
        k,
    )?;
    o.push(&names::operation(n.id, "update", Some(index), k)?, k)?;
    let replacement = rep::field_reference(r, &fields[index], k)?;
    o.push(
        "(work: &mut Work, store: &mut Store, entries: &crate::Entries, value: &",
        k,
    )?;
    o.push(&name, k)?;
    o.push(", replacement: ", k)?;
    crate::semantic::render::rust::emission::construction::input::parameter(r, replacement, o, k)?;
    o.push(") -> HostCall<", k)?;
    o.push(&name, k)?;
    o.push("> {\nlet mut packet = match crate::constructions::C_", k)?;
    o.push(&names::operation(n.id, "make", None, k)?, k)?;
    o.push("::open(work, entries) { Call::Completed(Ok(v)) => v, Call::Completed(Err(e)) => return Call::Completed(Err(e)), Call::Halted(s) => return Call::Halted(s) };\n", k)?;
    o.push("match packet.base(work, value) { Call::Completed(Ok(())) => {}, Call::Completed(Err(e)) => { packet.retire(); return Call::Completed(Err(e)); }, Call::Halted(s) => { packet.retire(); return Call::Halted(s); } }\nmatch packet.stage_", k)?;
    o.unsigned(index as u64, k)?;
    o.push("(work, store, entries, replacement) { Call::Completed(Ok(())) => {}, Call::Completed(Err(e)) => { packet.retire(); return Call::Completed(Err(e)); }, Call::Halted(s) => { packet.retire(); return Call::Halted(s); } }\npacket.finish(work, store, entries) }\n", k)?;
    o.declaration(
        n.id,
        crate::semantic::target_types::ValueOperationRoleV1::Update,
        Some(&fields[index].name),
        start,
        crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCall,
        crate::semantic::render::rust::emission::emission_ir::RustContextV1::WorkStoreEntries,
        k,
    )
}
fn tags<'a>(
    n: &TypeNode,
    tags: impl Iterator<Item = &'a str> + Clone,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let name = names::ty(n.id, k)?;
    o.push("#[derive(Debug, PartialEq, Eq)]\npub enum ", k)?;
    o.push(&name, k)?;
    o.push("View {\n", k)?;
    for (i, _) in tags.clone().enumerate() {
        o.push(" Case", k)?;
        o.unsigned(i as u64, k)?;
        o.push(",\n", k)?;
    }
    o.push("}\nimpl ", k)?;
    o.push(&name, k)?;
    o.push(
        "View { pub fn wire_tag(&self) -> &'static str { match self {\n",
        k,
    )?;
    for (i, tag) in tags.enumerate() {
        o.push(" Self::Case", k)?;
        o.unsigned(i as u64, k)?;
        o.push(" => ", k)?;
        o.literal(tag, k)?;
        o.push(",\n", k)?;
    }
    o.push("} } }\npub fn ", k)?;
    o.push(&names::operation(n.id, "view", None, k)?, k)?;
    o.push("(work: &mut Work, entries: &crate::Entries, value: &", k)?;
    o.push(&name, k)?;
    o.push(") -> HostCall<", k)?;
    o.push(&name, k)?;
    o.push("View> { entries.definitions.d", k)?;
    o.unsigned(u64::from(n.id.0), k)?;
    o.push(
        ".tag(work, &value.inner).map(|r| r.and_then(|tag| match tag {\n",
        k,
    )?;
    let count = match &n.shape {
        TypeShape::Enum { cases, .. } => cases.len(),
        TypeShape::Union { cases, .. } => cases.len(),
        _ => return Err(E::GraphInvalid),
    };
    for i in 0..count {
        o.unsigned(i as u64, k)?;
        o.push(" => Ok(", k)?;
        o.push(&name, k)?;
        o.push("View::Case", k)?;
        o.unsigned(i as u64, k)?;
        o.push("),\n", k)?;
    }
    o.push("_ => Err(HostMisuse::Type) })) }\n", k)?;
    for i in 0..count {
        let start = o.position();
        o.push("pub fn ", k)?;
        o.push(&names::operation(n.id, "match", Some(i), k)?, k)?;
        o.push("(work: &mut Work, entries: &crate::Entries, value: &", k)?;
        o.push(&name, k)?;
        o.push(") -> HostCall<bool> { entries.definitions.d", k)?;
        o.unsigned(u64::from(n.id.0), k)?;
        o.push(".tag(work, &value.inner).map(|r| r.map(|tag| tag == ", k)?;
        o.unsigned(i as u64, k)?;
        o.push(")) }\n", k)?;
        let member = match &n.shape {
            TypeShape::Enum { cases, .. } => &cases[i].name,
            TypeShape::Union { cases, .. } => &cases[i].name,
            _ => return Err(E::GraphInvalid),
        };
        o.declaration(
            n.id,
            crate::semantic::target_types::ValueOperationRoleV1::MatchView,
            Some(member),
            start,
            crate::semantic::render::rust::emission::emission_ir::RustResultV1::HostCall,
            crate::semantic::render::rust::emission::emission_ir::RustContextV1::WorkEntries,
            k,
        )?;
    }
    Ok(())
}

fn newtype(
    r: &TypeEmissionRequest,
    n: &TypeNode,
    underlying: TypeId,
    o: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    use crate::semantic::render::rust::emission::emission_ir::{RustContextV1, RustResultV1};
    use crate::semantic::target_types::ValueOperationRoleV1;
    let start = o.position();
    o.push("pub(crate) fn ", k)?;
    o.push(&names::operation(n.id, "unwrap", None, k)?, k)?;
    o.push("(work:&mut Work,entries:&crate::Entries,value:&", k)?;
    o.push(&names::ty(n.id, k)?, k)?;
    o.push(")->HostCall<", k)?;
    o.push(&names::ty(underlying, k)?, k)?;
    o.push(">{entries.definitions.p", k)?;
    o.unsigned(u64::from(n.id.0), k)?;
    o.push(
        "_0.field().project(work,&value.inner).map(|r|r.and_then(|v|v.ok_or(HostMisuse::Type)))",
        k,
    )?;
    crate::semantic::render::rust::emission::projection::carrier(r, underlying, false, o, k)?;
    o.push("}\n", k)?;
    o.declaration(
        n.id,
        ValueOperationRoleV1::Project,
        None,
        start,
        RustResultV1::HostCall,
        RustContextV1::WorkEntries,
        k,
    )
}
