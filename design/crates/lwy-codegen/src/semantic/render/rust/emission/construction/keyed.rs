//! Typed Set/Map construction from checked element or tuple occurrences.
use super::{RustConstructionStageV1, RustConstructionV1, aggregate::target, input};
use crate::semantic::{
    graph::{Digest, TypeId, TypeNode, TypeShape},
    render::rust::{
        names, representation as rep,
        text::{self, Text},
    },
    request::{ByteRange, TypeEmissionRequest},
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
};

pub(super) fn emit(
    request: &TypeEmissionRequest,
    node: &TypeNode,
    limit: u32,
    out: &mut Text,
    declarations: &mut Vec<RustConstructionV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let (key, value, entry) = match node.shape {
        TypeShape::Set(key) => (key, None, Some(key)),
        TypeShape::Map { key, value } => (key, Some(value), pair(request, key, value, k)?),
        _ => return Ok(()),
    };
    let ty = names::ty(node.id, k)?;
    let name = text::string(k, |o, k| {
        o.push("Keyed_", k)?;
        o.push(&ty, k)
    })?;
    names::checked(&name, limit, k)?;
    let start = out.position();
    out.push("pub(crate) struct ", k)?;
    out.push(&name, k)?;
    out.push("{limit:u64,args:", k)?;
    out.push(
        if value.is_some() {
            "MapArguments<"
        } else {
            "SetArguments<"
        },
        k,
    )?;
    rep::kind(request, key, out, k)?;
    if let Some(value) = value {
        out.push(",", k)?;
        rep::kind(request, value, out, k)?;
    }
    out.push(">}\nimpl ", k)?;
    out.push(&name, k)?;
    out.push("{\n", k)?;
    let open = out.position();
    out.push("pub(crate) fn open(work:&mut Work,entries:&Entries,count:usize)->HostCall<Self>{\nlet Some(seed)=entries.definitions.key_seed else{return Call::Completed(Err(HostMisuse::Type));};let keys=match entries.definitions.s", k)?;
    out.unsigned(u64::from(key.0), k)?;
    out.push(".registered_key(work,seed){Call::Completed(Ok(keys))=>keys,Call::Completed(Err(e))=>return Call::Completed(Err(e)),Call::Halted(s)=>return Call::Halted(s)};entries.definitions.s", k)?;
    out.unsigned(u64::from(node.id.0), k)?;
    out.push(
        ".keyed_arguments(work,&keys,count).map(|r|r.map(|args|Self{limit:count as u64,args}))}\n",
        k,
    )?;
    let open_span = ByteRange {
        start: open,
        end: out.position(),
    };
    let repeat = entry
        .map(|entry| stage(request, &name, entry, value.is_some(), out, k))
        .transpose()?;
    let finish = out.position();
    out.push(
        "pub(crate) fn finish(self,work:&mut Work,_store:&mut Store,_entries:&Entries)->HostCall<",
        k,
    )?;
    out.push(&ty, k)?;
    out.push(">{self.args.make(work,self.limit).map(|r|r.and_then(|result|result.map_err(|_|HostMisuse::Type)))}\n", k)?;
    let finish_span = ByteRange {
        start: finish,
        end: out.position(),
    };
    let retire = out.position();
    out.push("pub(crate) fn retire(self){self.args.retire();}\n", k)?;
    let retire_span = ByteRange {
        start: retire,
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
            stages: Vec::new(),
            base: None,
            repeat,
            counted: true,
            finish: (target(Some(&name), "finish", k)?, finish_span),
            retire: (target(Some(&name), "retire", k)?, retire_span),
            projection: false,
            artifact: Digest(String::new()),
        });
    }
    Ok(())
}

fn stage(
    request: &TypeEmissionRequest,
    name: &str,
    entry: TypeId,
    map: bool,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<RustConstructionStageV1, E> {
    let start = out.position();
    out.push("pub(crate) fn stage(&mut self,work:&mut Work,store:&mut Store,entries:&Entries,position:usize,value:", k)?;
    let borrowed = input::parameter(request, entry, out, k)?;
    out.push(")->HostCall<()>{let _=(&store,&entries);", k)?;
    if map {
        out.push(
            "self.args.set_entry(work,position,value,&entries.definitions.e",
            k,
        )?;
        out.unsigned(u64::from(entry.0), k)?;
        out.push("_0,&entries.definitions.e", k)?;
        out.unsigned(u64::from(entry.0), k)?;
        out.push("_1)", k)?;
    } else {
        let temporary = input::root(request, entry, out, k)?;
        out.push(
            if temporary {
                "self.args.set_owned(work,position,root)"
            } else {
                "self.args.set(work,position,root)"
            },
            k,
        )?;
    }
    out.push("}\n", k)?;
    Ok(RustConstructionStageV1 {
        stored: entry,
        supplied: entry,
        stage: target(Some(name), "stage", k)?,
        span: ByteRange {
            start,
            end: out.position(),
        },
        borrowed,
        supply: None,
    })
}

fn pair(
    request: &TypeEmissionRequest,
    key: TypeId,
    value: TypeId,
    k: &mut Kernel<'_, '_>,
) -> Result<Option<TypeId>, E> {
    let mut found = None;
    for node in &request.graph.nodes {
        k.unit()?;
        if matches!(&node.shape, TypeShape::Tuple(items) if items.as_slice() == [key,value])
            && found.replace(node.id).is_some()
        {
            return Err(E::DuplicateKey);
        }
    }
    Ok(found)
}
