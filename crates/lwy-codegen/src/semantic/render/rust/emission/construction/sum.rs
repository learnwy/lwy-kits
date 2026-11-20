//! Reserve and retain the checked builtin case argument on its original construction edge.
use super::super::builtin_sum;
use super::{RustConstructionStageV1, RustConstructionV1, aggregate::target};
use crate::semantic::{
    graph::{Digest, TypeId, TypeNode, TypeShape},
    render::rust::{
        names,
        text::{self, Text},
    },
    request::{ByteRange, TypeEmissionRequest},
    target_resource::{TargetResourceReadErrorV1 as E, wire::closed_wire::Kernel},
    target_types::ValueOperationRoleV1,
};

pub(super) fn emit(
    r: &TypeEmissionRequest,
    node: &TypeNode,
    limit: u32,
    out: &mut Text,
    declarations: &mut Vec<RustConstructionV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    if let TypeShape::Newtype { underlying, .. } = node.shape {
        let unwrap = names::operation(node.id, "unwrap", None, k)?;
        return packet(
            r,
            node.id,
            underlying,
            None,
            Some(node.id),
            &unwrap,
            true,
            limit,
            out,
            declarations,
            k,
        );
    }
    builtin_sum::cases(&node.shape, |case| {
        let make = names::operation(
            node.id,
            builtin_sum::stem(ValueOperationRoleV1::CaseMake)?,
            Some(case.tag as usize),
            k,
        )?;
        packet(
            r,
            node.id,
            node.id,
            Some(case.member),
            case.payload.map(|(id, _)| id),
            &make,
            false,
            limit,
            out,
            declarations,
            k,
        )
    })
}

fn packet(
    r: &TypeEmissionRequest,
    owner: TypeId,
    result: TypeId,
    member: Option<&str>,
    payload: Option<TypeId>,
    operation: &str,
    projection: bool,
    limit: u32,
    out: &mut Text,
    declarations: &mut Vec<RustConstructionV1>,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    let ty = names::ty(result, k)?;
    let name = text::string(k, |o, k| {
        o.push("S_", k)?;
        o.push(operation, k)
    })?;
    names::checked(&name, limit, k)?;
    let start = out.position();
    out.push("pub(crate) struct ", k)?;
    out.push(&name, k)?;
    out.push("{_memory:lwy_app_core::execution::MemoryLease,", k)?;
    if let Some(payload) = payload {
        out.push("value:Option<", k)?;
        out.push(&names::ty(payload, k)?, k)?;
        out.push(">,", k)?;
    }
    out.push("}\nimpl ", k)?;
    out.push(&name, k)?;
    out.push("{\n", k)?;
    let open = out.position();
    out.push("pub(crate) fn open(work:&mut Work,_entries:&Entries)->HostCall<Self>{work.reserve(std::mem::size_of::<Self>() as u64,1).map(|memory|Ok(Self{_memory:memory,", k)?;
    if payload.is_some() {
        out.push("value:None,", k)?;
    }
    out.push("}))}\n", k)?;
    let open_span = ByteRange {
        start: open,
        end: out.position(),
    };
    let mut stages = Vec::new();
    let mut borrowed = false;
    if let Some(payload) = payload {
        let stage = out.position();
        out.push("pub(crate) fn stage_0(&mut self,work:&mut Work,_store:&mut Store,_entries:&Entries,value:", k)?;
        borrowed = super::input::parameter(r, payload, out, k)?;
        out.push(")->HostCall<()>{if self.value.is_some(){return Call::Completed(Err(HostMisuse::Type));}", k)?;
        if borrowed {
            out.push(
                "value.try_clone(work).map(|r|r.map(|v|{self.value=Some(v);}))}\n",
                k,
            )?;
        } else {
            out.push(
                "work.charge(1).map(|()|{self.value=Some(value);Ok(())})}\n",
                k,
            )?;
        }
        if out.is_writing() {
            k.admit_items(1)?;
            stages.try_reserve_exact(1).map_err(|_| E::Limit)?;
            stages.push(RustConstructionStageV1 {
                stored: payload,
                supplied: payload,
                stage: target(Some(&name), "stage_0", k)?,
                span: ByteRange {
                    start: stage,
                    end: out.position(),
                },
                borrowed,
                supply: None,
            });
        }
    }
    let finish = out.position();
    out.push(
        "pub(crate) fn finish(self,work:&mut Work,store:&mut Store,entries:&Entries)->HostCall<",
        k,
    )?;
    out.push(&ty, k)?;
    out.push(">{let _=&store;", k)?;
    if payload.is_some() {
        out.push(
            "let Some(value)=self.value else{return Call::Completed(Err(HostMisuse::Type));};",
            k,
        )?;
    }
    out.push("let result=crate::values::", k)?;
    out.push(operation, k)?;
    out.push(
        if projection {
            "(work,entries"
        } else {
            "(work,store,entries"
        },
        k,
    )?;
    if payload.is_some() {
        out.push(if borrowed { ",&value" } else { ",value" }, k)?;
    }
    out.push(");", k)?;
    if borrowed {
        out.push("value.release();", k)?;
    }
    out.push("result}\n", k)?;
    let finish_span = ByteRange {
        start: finish,
        end: out.position(),
    };
    let retire = out.position();
    out.push("pub(crate) fn retire(self){", k)?;
    if borrowed {
        out.push("if let Some(value)=self.value{value.release();}", k)?;
    }
    out.push("}\n", k)?;
    let retire_span = ByteRange {
        start: retire,
        end: out.position(),
    };
    out.push("}\n", k)?;
    if out.is_writing() {
        k.admit_items(1)?;
        declarations.try_reserve(1).map_err(|_| E::Limit)?;
        declarations.push(RustConstructionV1 {
            ty: owner,
            member: member.map(|name| k.copy(&name.to_owned())).transpose()?,
            frame: target(None, &name, k)?,
            span: ByteRange {
                start,
                end: out.position(),
            },
            open: (target(Some(&name), "open", k)?, open_span),
            stages,
            base: None,
            repeat: None,
            counted: false,
            finish: (target(Some(&name), "finish", k)?, finish_span),
            retire: (target(Some(&name), "retire", k)?, retire_span),
            projection,
            artifact: Digest(String::new()),
        });
    }
    Ok(())
}
